//! Bàn của chi nhánh (D-03): CRUD và sinh token QR; quyền chi nhánh đã kiểm bởi `require_branch`.
use std::collections::HashSet;

use laravel::auth::Authenticated;
use laravel::db;
use laravel::prelude::*;
use laravel::validation::InvalidInput;
use serde::{Deserialize, Serialize};
use serde_json::{Value, json};

use crate::audit::{self, AuditEntry};
use crate::http::error::ApiError;
use crate::http::middleware::branches::BranchParam;
use crate::models::User;
use crate::services::tables as rules;

#[derive(Serialize, Clone)]
pub struct Table {
    id: i64,
    area_id: i64,
    name: String,
    seats: i64,
    qr_token: String,
    active: bool,
}

#[derive(Deserialize)]
pub struct TableParam {
    id: i64,
}

fn from_row(row: &laravel::db::AnyRow) -> laravel::Result<Table> {
    Ok(Table {
        id: row.try_get("id")?,
        area_id: row.try_get("area_id")?,
        name: row.try_get("name")?,
        seats: row.try_get("seats")?,
        qr_token: row.try_get("qr_token")?,
        active: row.try_get("active")?,
    })
}

fn invalid(field: &str, message: &str) -> laravel::Error {
    laravel::Error::new(422, InvalidInput::new().with(field, message))
}

async fn find(branch: i64, id: i64) -> laravel::Result<Table> {
    let row = db::query!(
        "SELECT id, area_id, name, seats, qr_token, active FROM tables WHERE id = {id} AND branch_id = {branch}"
    )
    .select_one()
    .await?;
    match row {
        Some(row) => from_row(&row),
        None => Err(ApiError::not_found("Không tìm thấy bàn.")),
    }
}

/// Giá trị đã kiểm của body tạo/sửa bàn.
struct Input {
    name: String,
    key: String,
    area_id: i64,
    seats: i64,
    active: bool,
}

/// `current` là bàn đang sửa: trường vắng mặt giữ giá trị cũ; khi tạo mới thì dùng mặc định (khu vực bắt buộc).
async fn checked_input(body: &Value, branch: i64, current: Option<&Table>) -> laravel::Result<Input> {
    let name = match (body.get("name"), current) {
        (Some(Value::String(raw)), _) => rules::clean_name(raw).map_err(|m| invalid("name", m))?,
        (None, Some(table)) => table.name.clone(),
        _ => return Err(invalid("name", "Tên bàn là bắt buộc.")),
    };
    let key = rules::name_key(&name);
    let except = current.map_or(0, |t| t.id);
    let taken = db::query!("SELECT id FROM tables WHERE branch_id = {branch} AND name_key = {key} AND id <> {except}")
        .select()
        .await?;
    if !taken.is_empty() {
        return Err(invalid("name", "Tên bàn đã tồn tại trong chi nhánh."));
    }

    let area_id = match (body.get("area_id"), current) {
        (Some(value), _) => value
            .as_i64()
            .ok_or_else(|| invalid("area_id", "Khu vực không hợp lệ."))?,
        (None, Some(table)) => table.area_id,
        _ => return Err(invalid("area_id", "Khu vực là bắt buộc.")),
    };
    let area = db::query!("SELECT id FROM areas WHERE id = {area_id} AND branch_id = {branch}")
        .select()
        .await?;
    if area.is_empty() {
        return Err(invalid("area_id", "Khu vực không thuộc chi nhánh này."));
    }

    let seats = match (body.get("seats"), current) {
        (Some(value), _) => value
            .as_i64()
            .ok_or_else(|| invalid("seats", "Số ghế phải là số nguyên."))
            .and_then(|n| rules::check_seats(n).map_err(|m| invalid("seats", m)))?,
        (None, Some(table)) => table.seats,
        _ => rules::DEFAULT_SEATS,
    };
    let active = match (body.get("active"), current) {
        (Some(value), _) => value
            .as_bool()
            .ok_or_else(|| invalid("active", "Trạng thái phải là true hoặc false."))?,
        (None, Some(table)) => table.active,
        _ => true,
    };
    Ok(Input {
        name,
        key,
        area_id,
        seats,
        active,
    })
}

/// GET /branches/{branch}/tables
pub async fn index(Params(param): Params<BranchParam>) -> laravel::Result<Json<Vec<Table>>> {
    let branch = param.branch;
    let rows = db::query!(
        "SELECT id, area_id, name, seats, qr_token, active FROM tables WHERE branch_id = {branch} ORDER BY area_id, id"
    )
    .select()
    .await?;
    Ok(Json(rows.iter().map(from_row).collect::<laravel::Result<_>>()?))
}

/// GET /branches/{branch}/tables/{id}
pub async fn show(
    Params(branch_param): Params<BranchParam>,
    Params(table_param): Params<TableParam>,
) -> laravel::Result<Json<Table>> {
    Ok(Json(find(branch_param.branch, table_param.id).await?))
}

/// POST /branches/{branch}/tables — token QR do hệ thống sinh, không nhận từ client.
pub async fn store(
    Authenticated(user): Authenticated<User>,
    Params(param): Params<BranchParam>,
    Json(body): Json<Value>,
) -> laravel::Result<(StatusCode, Json<Table>)> {
    let branch = param.branch;
    let input = checked_input(&body, branch, None).await?;

    let mut inserted = None;
    // Token ngẫu nhiên 24 ký tự gần như không thể trùng; nếu unique index vẫn từ chối thì thử lại với token khác.
    for _ in 0..3 {
        let token = rules::new_token();
        let result = db::query!(
            "INSERT INTO tables (branch_id, area_id, name, name_key, seats, qr_token, active, created_at, updated_at) \
             VALUES ({branch}, {input.area_id}, {input.name}, {input.key}, {input.seats}, {token}, {input.active}, NOW(), NOW())"
        )
        .insert()
        .await;
        match result {
            Ok(_) => {
                inserted = Some(token);
                break;
            }
            Err(error) => {
                let taken = db::query!("SELECT id FROM tables WHERE branch_id = {branch} AND name_key = {input.key}")
                    .select()
                    .await?;
                if !taken.is_empty() {
                    return Err(invalid("name", "Tên bàn đã tồn tại trong chi nhánh."));
                }
                let _ = error;
            }
        }
    }
    let Some(token) = inserted else {
        return Err(ApiError::abort(
            500,
            "token_failed",
            "Không sinh được mã QR, hãy thử lại.",
        ));
    };

    let id = db::query!("SELECT id FROM tables WHERE qr_token = {token}")
        .scalar::<i64>()
        .await?
        .unwrap_or_default();
    let created = find(branch, id).await?;
    audit::record(
        AuditEntry::new("table.create", "table")
            .user(user.id)
            .branch(branch)
            .entity_id(created.id)
            .after(json!(created)),
    )
    .await?;
    Ok((StatusCode::CREATED, Json(created)))
}

/// Tên trong `names` đã có trong chi nhánh (so theo `name_key`).
async fn clashing_names(branch: i64, names: &[String]) -> laravel::Result<Vec<String>> {
    let rows = db::query!("SELECT name_key FROM tables WHERE branch_id = {branch}")
        .select()
        .await?;
    let mut keys = HashSet::new();
    for row in &rows {
        let key: String = row.try_get("name_key")?;
        keys.insert(key);
    }
    Ok(names
        .iter()
        .filter(|name| keys.contains(&rules::name_key(name)))
        .cloned()
        .collect())
}

fn taken_error(names: &[String]) -> laravel::Error {
    invalid(
        "names",
        &format!("Tên bàn đã tồn tại trong chi nhánh: {}.", names.join(", ")),
    )
}

/// POST /branches/{branch}/tables/bulk — tạo cả lô hoặc không bàn nào (D-04); token do hệ thống sinh.
pub async fn bulk_store(
    Authenticated(user): Authenticated<User>,
    Params(param): Params<BranchParam>,
    Json(body): Json<Value>,
) -> laravel::Result<(StatusCode, Json<Vec<Table>>)> {
    let branch = param.branch;
    let area_id = body
        .get("area_id")
        .and_then(Value::as_i64)
        .ok_or_else(|| invalid("area_id", "Khu vực là bắt buộc."))?;
    let raw = match body.get("names") {
        Some(Value::Array(items)) => items
            .iter()
            .map(|item| {
                item.as_str()
                    .map(str::to_owned)
                    .ok_or_else(|| invalid("names", "Mỗi tên bàn phải là chuỗi."))
            })
            .collect::<laravel::Result<Vec<_>>>()?,
        _ => return Err(invalid("names", "Danh sách tên bàn là bắt buộc.")),
    };
    let names = rules::check_bulk_names(&raw).map_err(|m| invalid("names", &m))?;

    let area = db::query!("SELECT id FROM areas WHERE id = {area_id} AND branch_id = {branch}")
        .select()
        .await?;
    if area.is_empty() {
        return Err(invalid("area_id", "Khu vực không thuộc chi nhánh này."));
    }
    let taken = clashing_names(branch, &names).await?;
    if !taken.is_empty() {
        return Err(taken_error(&taken));
    }

    let inserted = db::transaction(async |_tx| {
        let mut ids = Vec::with_capacity(names.len());
        for name in &names {
            let key = rules::name_key(name);
            let token = rules::new_token();
            let (seats, active) = (rules::DEFAULT_SEATS, true);
            db::query!(
                "INSERT INTO tables (branch_id, area_id, name, name_key, seats, qr_token, active, created_at, updated_at) \
                 VALUES ({branch}, {area_id}, {name}, {key}, {seats}, {token}, {active}, NOW(), NOW())"
            )
            .insert()
            .await?;
            let id = db::query!("SELECT id FROM tables WHERE qr_token = {token}")
                .scalar::<i64>()
                .await?
                .unwrap_or_default();
            ids.push(id);
        }
        laravel::Result::Ok(ids)
    })
    .await;
    // Lỗi ghi: nếu do tên đã bị bàn khác chiếm giữa chừng thì báo đúng tên trùng; còn lại thì trả lỗi gốc.
    let ids = match inserted {
        Ok(ids) => ids,
        Err(error) => {
            let taken = clashing_names(branch, &names).await?;
            return Err(if taken.is_empty() { error } else { taken_error(&taken) });
        }
    };

    let mut created = Vec::with_capacity(ids.len());
    for id in ids {
        created.push(find(branch, id).await?);
    }
    for table in &created {
        audit::record(
            AuditEntry::new("table.create", "table")
                .user(user.id)
                .branch(branch)
                .entity_id(table.id)
                .after(json!(table)),
        )
        .await?;
    }
    Ok((StatusCode::CREATED, Json(created)))
}

/// PUT /branches/{branch}/tables/{id} — sửa tên, khu vực, số ghế, bật/tắt; không đổi token (đổi QR ở D-06).
pub async fn update(
    Authenticated(user): Authenticated<User>,
    Params(branch_param): Params<BranchParam>,
    Params(table_param): Params<TableParam>,
    Json(body): Json<Value>,
) -> laravel::Result<Json<Table>> {
    let (branch, id) = (branch_param.branch, table_param.id);
    let before = find(branch, id).await?;
    let input = checked_input(&body, branch, Some(&before)).await?;

    let updated = db::query!(
        "UPDATE tables SET name = {input.name}, name_key = {input.key}, area_id = {input.area_id}, \
         seats = {input.seats}, active = {input.active}, updated_at = NOW() WHERE id = {id} AND branch_id = {branch}"
    )
    .update()
    .await;
    if updated.is_err() {
        return Err(invalid("name", "Tên bàn đã tồn tại trong chi nhánh."));
    }

    let after = find(branch, id).await?;
    audit::record(
        AuditEntry::new("table.update", "table")
            .user(user.id)
            .branch(branch)
            .entity_id(id)
            .before(json!(before))
            .after(json!(after)),
    )
    .await?;
    Ok(Json(after))
}

/// POST /branches/{branch}/tables/{id}/rotate-qr — đổi QR (thu hồi token), D-06: token cũ hết hiệu lực ngay.
pub async fn rotate_qr(
    Authenticated(user): Authenticated<User>,
    Params(branch_param): Params<BranchParam>,
    Params(table_param): Params<TableParam>,
) -> laravel::Result<Json<Table>> {
    let (branch, id) = (branch_param.branch, table_param.id);
    find(branch, id).await?;

    let mut rotated = false;
    for _ in 0..3 {
        let token = rules::new_token();
        let result = db::query!(
            "UPDATE tables SET qr_token = {token}, updated_at = NOW() WHERE id = {id} AND branch_id = {branch}"
        )
        .update()
        .await;
        if result.is_ok() {
            rotated = true;
            break;
        }
    }
    if !rotated {
        return Err(ApiError::abort(
            500,
            "token_failed",
            "Không đổi được mã QR, hãy thử lại.",
        ));
    }

    let after = find(branch, id).await?;
    audit::record(
        AuditEntry::new("table.rotate_qr", "table")
            .user(user.id)
            .branch(branch)
            .entity_id(id),
    )
    .await?;
    Ok(Json(after))
}

/// DELETE /branches/{branch}/tables/{id}
pub async fn destroy(
    Authenticated(user): Authenticated<User>,
    Params(branch_param): Params<BranchParam>,
    Params(table_param): Params<TableParam>,
) -> laravel::Result<StatusCode> {
    let (branch, id) = (branch_param.branch, table_param.id);
    let before = find(branch, id).await?;

    db::query!("DELETE FROM tables WHERE id = {id} AND branch_id = {branch}")
        .update()
        .await?;

    audit::record(
        AuditEntry::new("table.delete", "table")
            .user(user.id)
            .branch(branch)
            .entity_id(id)
            .before(json!(before)),
    )
    .await?;
    Ok(StatusCode::NO_CONTENT)
}

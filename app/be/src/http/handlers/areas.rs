//! Khu vực của chi nhánh (D-01): thêm/đổi tên/sắp xếp/xóa; quyền chi nhánh đã kiểm bởi `require_branch`.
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
use crate::services::areas as rules;

#[derive(Serialize, Clone)]
pub struct Area {
    id: i64,
    name: String,
    sort: i64,
}

#[derive(Deserialize)]
pub struct AreaParam {
    id: i64,
}

fn from_row(row: &laravel::db::AnyRow) -> laravel::Result<Area> {
    Ok(Area {
        id: row.try_get("id")?,
        name: row.try_get("name")?,
        sort: row.try_get("sort")?,
    })
}

fn invalid(field: &str, message: &str) -> laravel::Error {
    laravel::Error::new(422, InvalidInput::new().with(field, message))
}

async fn list(branch: i64) -> laravel::Result<Vec<Area>> {
    let rows = db::query!("SELECT id, name, sort FROM areas WHERE branch_id = {branch} ORDER BY sort, id")
        .select()
        .await?;
    rows.iter().map(from_row).collect()
}

async fn find(branch: i64, id: i64) -> laravel::Result<Area> {
    let row = db::query!("SELECT id, name, sort FROM areas WHERE id = {id} AND branch_id = {branch}")
        .select_one()
        .await?;
    match row {
        Some(row) => from_row(&row),
        None => Err(ApiError::not_found("Không tìm thấy khu vực.")),
    }
}

/// Tên hợp lệ và chưa trùng trong chi nhánh; trả về `(tên, khóa)`.
async fn checked_name(body: &Value, branch: i64, except: i64) -> laravel::Result<(String, String)> {
    let Some(Value::String(raw)) = body.get("name") else {
        return Err(invalid("name", "Tên khu vực là bắt buộc."));
    };
    let name = rules::clean_name(raw).map_err(|m| invalid("name", m))?;
    let key = rules::name_key(&name);
    let taken = db::query!("SELECT id FROM areas WHERE branch_id = {branch} AND name_key = {key} AND id <> {except}")
        .select()
        .await?;
    if !taken.is_empty() {
        return Err(invalid("name", "Tên khu vực đã tồn tại trong chi nhánh."));
    }
    Ok((name, key))
}

/// GET /branches/{branch}/areas
pub async fn index(Params(param): Params<BranchParam>) -> laravel::Result<Json<Vec<Area>>> {
    Ok(Json(list(param.branch).await?))
}

/// POST /branches/{branch}/areas
pub async fn store(
    Authenticated(user): Authenticated<User>,
    Params(param): Params<BranchParam>,
    Json(body): Json<Value>,
) -> laravel::Result<(StatusCode, Json<Area>)> {
    let branch = param.branch;
    let (name, key) = checked_name(&body, branch, 0).await?;
    let next = db::query!("SELECT COALESCE(MAX(sort), 0) + 1 FROM areas WHERE branch_id = {branch}")
        .scalar::<i64>()
        .await?
        .unwrap_or(1);

    let inserted = db::query!(
        "INSERT INTO areas (branch_id, name, name_key, sort, created_at, updated_at) \
         VALUES ({branch}, {name}, {key}, {next}, NOW(), NOW())"
    )
    .insert()
    .await;
    if let Err(error) = inserted {
        // Hai yêu cầu cùng lúc tranh một tên: unique index chặn, trả lại lỗi theo trường.
        let taken = db::query!("SELECT id FROM areas WHERE branch_id = {branch} AND name_key = {key}")
            .select()
            .await?;
        if taken.is_empty() {
            return Err(error);
        }
        return Err(invalid("name", "Tên khu vực đã tồn tại trong chi nhánh."));
    }

    let id = db::query!("SELECT id FROM areas WHERE branch_id = {branch} AND name_key = {key}")
        .scalar::<i64>()
        .await?
        .unwrap_or_default();
    let created = find(branch, id).await?;
    audit::record(
        AuditEntry::new("area.create", "area")
            .user(user.id)
            .branch(branch)
            .entity_id(created.id)
            .after(json!(created)),
    )
    .await?;
    Ok((StatusCode::CREATED, Json(created)))
}

/// PUT /branches/{branch}/areas/{id}
pub async fn update(
    Authenticated(user): Authenticated<User>,
    Params(branch_param): Params<BranchParam>,
    Params(area_param): Params<AreaParam>,
    Json(body): Json<Value>,
) -> laravel::Result<Json<Area>> {
    let (branch, id) = (branch_param.branch, area_param.id);
    let before = find(branch, id).await?;
    let (name, key) = checked_name(&body, branch, id).await?;

    let updated = db::query!(
        "UPDATE areas SET name = {name}, name_key = {key}, updated_at = NOW() WHERE id = {id} AND branch_id = {branch}"
    )
    .update()
    .await;
    if updated.is_err() {
        return Err(invalid("name", "Tên khu vực đã tồn tại trong chi nhánh."));
    }

    let after = find(branch, id).await?;
    audit::record(
        AuditEntry::new("area.update", "area")
            .user(user.id)
            .branch(branch)
            .entity_id(id)
            .before(json!(before))
            .after(json!(after)),
    )
    .await?;
    Ok(Json(after))
}

/// POST /branches/{branch}/areas/reorder — `{ "ids": [...] }` là toàn bộ khu vực theo thứ tự mới.
pub async fn reorder(
    Authenticated(user): Authenticated<User>,
    Params(param): Params<BranchParam>,
    Json(body): Json<Value>,
) -> laravel::Result<Json<Vec<Area>>> {
    let branch = param.branch;
    let ids: Vec<i64> = body
        .get("ids")
        .and_then(Value::as_array)
        .and_then(|items| items.iter().map(Value::as_i64).collect())
        .ok_or_else(|| invalid("ids", "Danh sách khu vực phải là mảng số."))?;

    let before = list(branch).await?;
    let existing: Vec<i64> = before.iter().map(|a| a.id).collect();
    rules::check_order(&ids, &existing).map_err(|m| invalid("ids", m))?;

    for (index, id) in ids.iter().enumerate() {
        let sort = index as i64 + 1;
        db::query!("UPDATE areas SET sort = {sort}, updated_at = NOW() WHERE id = {id} AND branch_id = {branch}")
            .update()
            .await?;
    }

    let after = list(branch).await?;
    audit::record(
        AuditEntry::new("area.reorder", "area")
            .user(user.id)
            .branch(branch)
            .before(json!(before))
            .after(json!(after)),
    )
    .await?;
    Ok(Json(after))
}

/// DELETE /branches/{branch}/areas/{id} — còn bàn thì 409 `area_not_empty`.
pub async fn destroy(
    Authenticated(user): Authenticated<User>,
    Params(branch_param): Params<BranchParam>,
    Params(area_param): Params<AreaParam>,
) -> laravel::Result<StatusCode> {
    let (branch, id) = (branch_param.branch, area_param.id);
    let before = find(branch, id).await?;
    rules::ensure_deletable(rules::count_tables(id).await?)?;

    db::query!("DELETE FROM areas WHERE id = {id} AND branch_id = {branch}")
        .update()
        .await?;

    audit::record(
        AuditEntry::new("area.delete", "area")
            .user(user.id)
            .branch(branch)
            .entity_id(id)
            .before(json!(before)),
    )
    .await?;
    Ok(StatusCode::NO_CONTENT)
}

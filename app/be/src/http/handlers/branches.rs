//! Chi nhánh (B-03): Owner tạo/sửa; Owner + Manager xem (Manager chỉ chi nhánh được giao).
use laravel::auth::Authenticated;
use laravel::db;
use laravel::prelude::*;
use laravel::validation::InvalidInput;
use serde::Serialize;
use serde_json::{Value, json};

use crate::audit::{self, AuditEntry};
use crate::http::error::ApiError;
use crate::http::middleware::branches::branch_scope;
use crate::models::User;
use crate::services::branches as rules;

#[derive(Serialize, Clone)]
pub struct Branch {
    id: i64,
    code: String,
    name: String,
    address: Option<String>,
    phone: Option<String>,
    status: String,
    ordering_enabled: bool,
    auto_confirm: bool,
    kitchen_alert_minutes: i64,
}

fn from_row(row: &laravel::db::AnyRow) -> laravel::Result<Branch> {
    Ok(Branch {
        id: row.try_get("id")?,
        code: row.try_get("code")?,
        name: row.try_get("name")?,
        address: row.try_get("address")?,
        phone: row.try_get("phone")?,
        status: row.try_get("status")?,
        ordering_enabled: row.try_get("ordering_enabled")?,
        auto_confirm: row.try_get("auto_confirm")?,
        kitchen_alert_minutes: row.try_get("kitchen_alert_minutes")?,
    })
}

async fn find(id: i64) -> laravel::Result<Branch> {
    let row = db::query!(
        "SELECT id, code, name, address, phone, status, ordering_enabled, auto_confirm, kitchen_alert_minutes \
         FROM branches WHERE id = {id}"
    )
    .select_one()
    .await?;
    match row {
        Some(row) => from_row(&row),
        None => Err(ApiError::not_found("Không tìm thấy chi nhánh.")),
    }
}

fn invalid(field: &str, message: &str) -> laravel::Error {
    laravel::Error::new(422, InvalidInput::new().with(field, message))
}

fn text_field(body: &Value, key: &str, label: &str) -> Result<Option<String>, laravel::Error> {
    match body.get(key) {
        None | Some(Value::Null) => Ok(None),
        Some(Value::String(s)) => Ok(Some(s.clone())),
        Some(_) => Err(invalid(key, &format!("{label} phải là chuỗi."))),
    }
}

struct Draft {
    code: String,
    name: String,
    address: Option<String>,
    phone: Option<String>,
}

/// Kiểm toàn bộ trường, gom lỗi theo từng trường; `current_id` là chi nhánh đang sửa (loại khỏi kiểm trùng mã).
async fn validate(body: &Value, current_id: Option<i64>) -> laravel::Result<Draft> {
    let code_raw = text_field(body, "code", "Mã chi nhánh")?;
    let name_raw = text_field(body, "name", "Tên chi nhánh")?;
    let address_raw = text_field(body, "address", "Địa chỉ")?;
    let phone_raw = text_field(body, "phone", "Số điện thoại")?;

    let code = rules::clean_code(code_raw.as_deref().unwrap_or(""));
    let name = rules::clean_name(name_raw.as_deref().unwrap_or(""));
    let address = rules::clean_address(address_raw.as_deref());
    let phone = rules::clean_phone(phone_raw.as_deref());

    let mut code_taken = false;
    if let Ok(code) = &code {
        let other = current_id.unwrap_or(0);
        let rows = db::query!("SELECT id FROM branches WHERE code = {code} AND id <> {other}")
            .select()
            .await?;
        code_taken = !rows.is_empty();
    }

    let mut errors = InvalidInput::new();
    if let Err(m) = &code {
        errors = errors.with("code", *m);
    } else if code_taken {
        errors = errors.with("code", "Mã chi nhánh đã được dùng.");
    }
    if let Err(m) = &name {
        errors = errors.with("name", *m);
    }
    if let Err(m) = &address {
        errors = errors.with("address", *m);
    }
    if let Err(m) = &phone {
        errors = errors.with("phone", *m);
    }
    if !errors.is_empty() {
        return Err(laravel::Error::new(422, errors));
    }
    Ok(Draft {
        code: code.unwrap_or_default(),
        name: name.unwrap_or_default(),
        address: address.unwrap_or_default(),
        phone: phone.unwrap_or_default(),
    })
}

/// GET /branches — Owner: tất cả; Manager: chi nhánh được giao.
pub async fn index(Authenticated(user): Authenticated<User>) -> laravel::Result<Json<Vec<Branch>>> {
    let rows = db::query!(
        "SELECT id, code, name, address, phone, status, ordering_enabled, auto_confirm, kitchen_alert_minutes \
         FROM branches ORDER BY name, id"
    )
    .select()
    .await?;
    let scope = branch_scope(&user).await?;
    let mut list = Vec::new();
    for row in &rows {
        let branch = from_row(row)?;
        if scope.contains(branch.id) {
            list.push(branch);
        }
    }
    Ok(Json(list))
}

/// GET /branches/{branch} — quyền chi nhánh đã kiểm bởi `require_branch`.
pub async fn show(Params(id): Params<i64>) -> laravel::Result<Json<Branch>> {
    Ok(Json(find(id).await?))
}

/// POST /branches — Owner tạo; mặc định theo cột DB (active, tự xác nhận tắt, cho gọi món bật).
pub async fn store(
    Authenticated(user): Authenticated<User>,
    Json(body): Json<Value>,
) -> laravel::Result<(StatusCode, Json<Branch>)> {
    let draft = validate(&body, None).await?;
    let inserted = db::query!(
        "INSERT INTO branches (code, name, address, phone, created_at, updated_at) \
         VALUES ({draft.code}, {draft.name}, {draft.address}, {draft.phone}, NOW(), NOW())"
    )
    .insert()
    .await;
    if let Err(error) = inserted {
        // Hai yêu cầu cùng lúc tranh một mã: unique index chặn, trả lại lỗi theo trường.
        let taken = db::query!("SELECT id FROM branches WHERE code = {draft.code}")
            .select()
            .await?;
        if taken.is_empty() {
            return Err(error);
        }
        return Err(invalid("code", "Mã chi nhánh đã được dùng."));
    }

    let id = db::query!("SELECT id FROM branches WHERE code = {draft.code}")
        .scalar::<i64>()
        .await?
        .unwrap_or_default();
    let created = find(id).await?;
    audit::record(
        AuditEntry::new("branch.create", "branch")
            .user(user.id)
            .branch(id)
            .entity_id(id)
            .after(json!(created)),
    )
    .await?;
    Ok((StatusCode::CREATED, Json(created)))
}

/// PUT /branches/{branch} — Owner thay code, name, address, phone.
pub async fn update(
    Authenticated(user): Authenticated<User>,
    Params(id): Params<i64>,
    Json(body): Json<Value>,
) -> laravel::Result<Json<Branch>> {
    let before = find(id).await?;
    let draft = validate(&body, Some(id)).await?;
    db::query!(
        "UPDATE branches SET code = {draft.code}, name = {draft.name}, address = {draft.address}, \
         phone = {draft.phone}, updated_at = NOW() WHERE id = {id}"
    )
    .update()
    .await?;

    let after = find(id).await?;
    audit::record(
        AuditEntry::new("branch.update", "branch")
            .user(user.id)
            .branch(id)
            .entity_id(id)
            .before(json!(before))
            .after(json!(after)),
    )
    .await?;
    Ok(Json(after))
}

/// Có bàn nào của chi nhánh còn phiên đang mở (BR-16).
async fn has_open_table_sessions(branch_id: i64) -> laravel::Result<bool> {
    let rows = db::query!("SELECT id FROM table_sessions WHERE branch_id = {branch_id} AND status = 'open' LIMIT 1")
        .select()
        .await?;
    Ok(!rows.is_empty())
}

/// POST /branches/{branch}/pause — Owner tạm đóng (B-08); chặn nếu không `active` hoặc còn phiên bàn mở (BR-16).
pub async fn pause(Authenticated(user): Authenticated<User>, Params(id): Params<i64>) -> laravel::Result<Json<Branch>> {
    let before = find(id).await?;
    if before.status != "active" {
        return Err(ApiError::conflict(
            "Chi nhánh không ở trạng thái đang hoạt động, không thể tạm đóng.",
        ));
    }
    if has_open_table_sessions(id).await? {
        return Err(ApiError::conflict(
            "Chi nhánh còn bàn đang mở phiên, hãy đóng hết bàn trước khi tạm đóng chi nhánh.",
        ));
    }

    db::query!("UPDATE branches SET status = 'paused', updated_at = NOW() WHERE id = {id}")
        .update()
        .await?;

    let after = find(id).await?;
    audit::record(
        AuditEntry::new("branch.pause", "branch")
            .user(user.id)
            .branch(id)
            .entity_id(id)
            .before(json!(before))
            .after(json!(after)),
    )
    .await?;
    Ok(Json(after))
}

/// POST /branches/{branch}/reopen — Owner mở lại chi nhánh đang tạm đóng (B-08).
pub async fn reopen(
    Authenticated(user): Authenticated<User>,
    Params(id): Params<i64>,
) -> laravel::Result<Json<Branch>> {
    let before = find(id).await?;
    if before.status != "paused" {
        return Err(ApiError::conflict(
            "Chi nhánh không ở trạng thái tạm đóng, không thể mở lại.",
        ));
    }

    db::query!("UPDATE branches SET status = 'active', updated_at = NOW() WHERE id = {id}")
        .update()
        .await?;

    let after = find(id).await?;
    audit::record(
        AuditEntry::new("branch.reopen", "branch")
            .user(user.id)
            .branch(id)
            .entity_id(id)
            .before(json!(before))
            .after(json!(after)),
    )
    .await?;
    Ok(Json(after))
}

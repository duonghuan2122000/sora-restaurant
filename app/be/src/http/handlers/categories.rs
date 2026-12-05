//! Danh mục menu chung (C-01): Owner thêm/sửa/ẩn/xóa, khung giờ hiển thị tùy chọn.
use laravel::auth::Authenticated;
use laravel::db;
use laravel::prelude::*;
use laravel::validation::InvalidInput;
use serde::Serialize;
use serde_json::{Value, json};

use crate::audit::{self, AuditEntry};
use crate::http::error::ApiError;
use crate::models::User;
use crate::services::categories as rules;
use crate::services::menu_items as menu_rules;

#[derive(Serialize, Clone)]
pub struct Category {
    id: i64,
    name: String,
    sort: i64,
    visible: bool,
    time_from: Option<String>,
    time_to: Option<String>,
}

fn from_row(row: &laravel::db::AnyRow) -> laravel::Result<Category> {
    Ok(Category {
        id: row.try_get("id")?,
        name: row.try_get("name")?,
        sort: row.try_get("sort")?,
        visible: row.try_get("visible")?,
        time_from: row.try_get("time_from")?,
        time_to: row.try_get("time_to")?,
    })
}

async fn find(id: i64) -> laravel::Result<Category> {
    let row = db::query!(
        "SELECT id, name, sort, visible, time_from, time_to FROM categories \
         WHERE id = {id} AND deleted_at IS NULL AND branch_id IS NULL"
    )
    .select_one()
    .await?;
    match row {
        Some(row) => from_row(&row),
        None => Err(ApiError::not_found("Không tìm thấy danh mục.")),
    }
}

fn invalid(field: &str, message: &str) -> laravel::Error {
    laravel::Error::new(422, InvalidInput::new().with(field, message))
}

/// Giá trị chuỗi hoặc null của trường khung giờ trong body.
fn time_field(body: &Value, key: &str) -> Result<Option<Option<String>>, laravel::Error> {
    match body.get(key) {
        None => Ok(None),
        Some(Value::Null) => Ok(Some(None)),
        Some(Value::String(s)) if s.trim().is_empty() => Ok(Some(None)),
        Some(Value::String(s)) => Ok(Some(Some(s.trim().to_owned()))),
        Some(_) => Err(invalid(key, "Giờ phải là chuỗi HH:MM.")),
    }
}

fn bool_field(body: &Value, key: &str) -> Result<Option<bool>, laravel::Error> {
    match body.get(key) {
        None => Ok(None),
        Some(Value::Bool(b)) => Ok(Some(*b)),
        Some(_) => Err(invalid(key, "Giá trị phải là true hoặc false.")),
    }
}

/// Dữ liệu sau khi gộp body vào danh mục hiện có (hoặc mặc định khi thêm mới).
struct Draft {
    name: String,
    visible: bool,
    window: Option<(String, String)>,
}

async fn merge(body: &Value, current: Option<&Category>) -> laravel::Result<Draft> {
    let name = match body.get("name") {
        Some(Value::String(s)) => rules::clean_name(s).map_err(|m| invalid("name", m))?,
        Some(_) => return Err(invalid("name", "Tên danh mục phải là chuỗi.")),
        None => match current {
            Some(c) => c.name.clone(),
            None => return Err(invalid("name", "Tên danh mục là bắt buộc.")),
        },
    };
    if rules::name_taken(&name, current.map(|c| c.id)).await? {
        return Err(invalid("name", "Tên danh mục đã tồn tại."));
    }

    let visible = bool_field(body, "visible")?.unwrap_or_else(|| current.is_none_or(|c| c.visible));

    let from = time_field(body, "time_from")?.unwrap_or_else(|| current.and_then(|c| c.time_from.clone()));
    let to = time_field(body, "time_to")?.unwrap_or_else(|| current.and_then(|c| c.time_to.clone()));
    let window = rules::clean_window(from.as_deref(), to.as_deref()).map_err(|(f, m)| invalid(f, m))?;

    Ok(Draft { name, visible, window })
}

async fn list() -> laravel::Result<Vec<Category>> {
    let rows = db::query!(
        "SELECT id, name, sort, visible, time_from, time_to FROM categories \
         WHERE deleted_at IS NULL AND branch_id IS NULL ORDER BY sort, id"
    )
    .select()
    .await?;
    rows.iter().map(from_row).collect()
}

/// GET /menu/categories
pub async fn index() -> laravel::Result<Json<Vec<Category>>> {
    Ok(Json(list().await?))
}

/// POST /menu/categories/reorder — `{ "ids": [...] }` là toàn bộ danh mục theo thứ tự mới (C-13).
pub async fn reorder(
    Authenticated(user): Authenticated<User>,
    Json(body): Json<Value>,
) -> laravel::Result<Json<Vec<Category>>> {
    let ids: Vec<i64> = body
        .get("ids")
        .and_then(Value::as_array)
        .and_then(|items| items.iter().map(Value::as_i64).collect())
        .ok_or_else(|| invalid("ids", "Danh sách danh mục phải là mảng số."))?;

    let before = list().await?;
    let existing: Vec<i64> = before.iter().map(|c| c.id).collect();
    menu_rules::check_order(&ids, &existing).map_err(|m| invalid("ids", m))?;

    for (index, id) in ids.iter().enumerate() {
        let sort = index as i64 + 1;
        db::query!("UPDATE categories SET sort = {sort}, updated_at = CURRENT_TIMESTAMP WHERE id = {id}")
            .update()
            .await?;
    }

    let after = list().await?;
    audit::record(
        AuditEntry::new("category.reorder", "category")
            .user(user.id)
            .before(json!(before))
            .after(json!(after)),
    )
    .await?;
    Ok(Json(after))
}

/// GET /menu/categories/{id}
pub async fn show(Params(id): Params<i64>) -> laravel::Result<Json<Category>> {
    Ok(Json(find(id).await?))
}

/// POST /menu/categories
pub async fn store(
    Authenticated(user): Authenticated<User>,
    Json(body): Json<Value>,
) -> laravel::Result<(StatusCode, Json<Category>)> {
    let draft = merge(&body, None).await?;
    let key = rules::name_key(&draft.name);
    let (from, to) = draft.window.unzip();
    let next = db::query!("SELECT COALESCE(MAX(sort), 0) + 1 FROM categories WHERE deleted_at IS NULL")
        .scalar::<i64>()
        .await?
        .unwrap_or(1);

    db::query!(
        "INSERT INTO categories (name, name_key, sort, visible, time_from, time_to) \
         VALUES ({draft.name}, {key}, {next}, {draft.visible}, {from}, {to})"
    )
    .insert()
    .await?;

    let id = db::query!("SELECT MAX(id) FROM categories WHERE name_key = {key} AND deleted_at IS NULL")
        .scalar::<i64>()
        .await?
        .unwrap_or_default();
    let created = find(id).await?;

    audit::record(
        AuditEntry::new("category.create", "category")
            .user(user.id)
            .entity_id(created.id)
            .after(json!(created)),
    )
    .await?;
    Ok((StatusCode::CREATED, Json(created)))
}

/// PUT /menu/categories/{id}
pub async fn update(
    Authenticated(user): Authenticated<User>,
    Params(id): Params<i64>,
    Json(body): Json<Value>,
) -> laravel::Result<Json<Category>> {
    let before = find(id).await?;
    let draft = merge(&body, Some(&before)).await?;
    let key = rules::name_key(&draft.name);
    let (from, to) = draft.window.unzip();

    db::query!(
        "UPDATE categories SET name = {draft.name}, name_key = {key}, visible = {draft.visible}, \
         time_from = {from}, time_to = {to}, updated_at = CURRENT_TIMESTAMP WHERE id = {id}"
    )
    .update()
    .await?;

    let after = find(id).await?;
    audit::record(
        AuditEntry::new("category.update", "category")
            .user(user.id)
            .entity_id(id)
            .before(json!(before))
            .after(json!(after)),
    )
    .await?;
    Ok(Json(after))
}

/// DELETE /menu/categories/{id} — xóa mềm; còn món thì 409 `category_not_empty`.
pub async fn destroy(Authenticated(user): Authenticated<User>, Params(id): Params<i64>) -> laravel::Result<StatusCode> {
    let before = find(id).await?;
    rules::ensure_deletable(rules::count_items(id).await?)?;

    db::query!("UPDATE categories SET deleted_at = CURRENT_TIMESTAMP WHERE id = {id}")
        .update()
        .await?;

    audit::record(
        AuditEntry::new("category.delete", "category")
            .user(user.id)
            .entity_id(id)
            .before(json!(before)),
    )
    .await?;
    Ok(StatusCode::NO_CONTENT)
}

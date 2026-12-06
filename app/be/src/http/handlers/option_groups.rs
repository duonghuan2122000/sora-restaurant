//! Nhóm tùy chọn & lựa chọn của menu chung (C-09): Owner thêm/sửa/xóa, dùng chung cho nhiều món.
use laravel::auth::Authenticated;
use laravel::db;
use laravel::prelude::*;
use laravel::validation::InvalidInput;
use serde::{Deserialize, Serialize};
use serde_json::{Value, json};

use crate::audit::{self, AuditEntry};
use crate::http::error::ApiError;
use crate::models::User;
use crate::services::option_groups as rules;

#[derive(Deserialize)]
pub struct GroupParam {
    group: i64,
}

#[derive(Deserialize)]
pub struct OptionParam {
    id: i64,
}

#[derive(Serialize, Clone)]
pub struct Option {
    id: i64,
    name: String,
    price_delta: i64,
    sold_out: bool,
    sort: i64,
}

#[derive(Serialize, Clone)]
pub struct OptionGroup {
    id: i64,
    name: String,
    min_select: i64,
    max_select: i64,
    sort: i64,
    options: Vec<Option>,
}

impl OptionGroup {
    pub fn id(&self) -> i64 {
        self.id
    }
}

fn option_from_row(row: &laravel::db::AnyRow) -> laravel::Result<Option> {
    Ok(Option {
        id: row.try_get("id")?,
        name: row.try_get("name")?,
        price_delta: row.try_get("price_delta")?,
        sold_out: row.try_get("sold_out")?,
        sort: row.try_get("sort")?,
    })
}

async fn list_options(group_id: i64) -> laravel::Result<Vec<Option>> {
    let rows = db::query!(
        "SELECT id, name, price_delta, sold_out, sort FROM options \
         WHERE group_id = {group_id} AND deleted_at IS NULL ORDER BY sort, id"
    )
    .select()
    .await?;
    rows.iter().map(option_from_row).collect()
}

pub async fn group_from_row(row: &laravel::db::AnyRow) -> laravel::Result<OptionGroup> {
    let id: i64 = row.try_get("id")?;
    Ok(OptionGroup {
        id,
        name: row.try_get("name")?,
        min_select: row.try_get("min_select")?,
        max_select: row.try_get("max_select")?,
        sort: row.try_get("sort")?,
        options: list_options(id).await?,
    })
}

pub async fn find_group(id: i64) -> laravel::Result<OptionGroup> {
    let row = db::query!(
        "SELECT id, name, min_select, max_select, sort FROM option_groups \
         WHERE id = {id} AND deleted_at IS NULL"
    )
    .select_one()
    .await?;
    match row {
        Some(row) => group_from_row(&row).await,
        None => Err(ApiError::not_found("Không tìm thấy nhóm tùy chọn.")),
    }
}

/// Lựa chọn thuộc đúng nhóm trên URL, chưa xóa.
async fn find_option(group_id: i64, id: i64) -> laravel::Result<Option> {
    let row = db::query!(
        "SELECT id, name, price_delta, sold_out, sort FROM options \
         WHERE id = {id} AND group_id = {group_id} AND deleted_at IS NULL"
    )
    .select_one()
    .await?;
    match row {
        Some(row) => option_from_row(&row),
        None => Err(ApiError::not_found("Không tìm thấy lựa chọn.")),
    }
}

fn invalid(field: &str, message: &str) -> laravel::Error {
    laravel::Error::new(422, InvalidInput::new().with(field, message))
}

fn i64_field(body: &Value, key: &str) -> Result<std::option::Option<i64>, laravel::Error> {
    match body.get(key) {
        None => Ok(None),
        Some(Value::Number(n)) => n
            .as_i64()
            .map(Some)
            .ok_or_else(|| invalid(key, "Giá trị phải là số nguyên.")),
        Some(_) => Err(invalid(key, "Giá trị phải là số nguyên.")),
    }
}

fn bool_field(body: &Value, key: &str) -> Result<std::option::Option<bool>, laravel::Error> {
    match body.get(key) {
        None => Ok(None),
        Some(Value::Bool(b)) => Ok(Some(*b)),
        Some(_) => Err(invalid(key, "Giá trị phải là true hoặc false.")),
    }
}

struct GroupDraft {
    name: String,
    min_select: i64,
    max_select: i64,
}

fn merge_group(body: &Value, current: std::option::Option<&OptionGroup>) -> laravel::Result<GroupDraft> {
    let name = match body.get("name") {
        Some(Value::String(s)) => rules::clean_name(s).map_err(|m| invalid("name", m))?,
        Some(_) => return Err(invalid("name", "Tên phải là chuỗi.")),
        None => match current {
            Some(g) => g.name.clone(),
            None => return Err(invalid("name", "Tên là bắt buộc.")),
        },
    };

    let min_select = i64_field(body, "min_select")?.unwrap_or_else(|| current.map_or(0, |g| g.min_select));
    let max_select = i64_field(body, "max_select")?.unwrap_or_else(|| current.map_or(1, |g| g.max_select));
    let (min_select, max_select) = rules::clean_bounds(min_select, max_select).map_err(|(f, m)| invalid(f, m))?;

    Ok(GroupDraft {
        name,
        min_select,
        max_select,
    })
}

struct OptionDraft {
    name: String,
    price_delta: i64,
    sold_out: bool,
}

fn merge_option(body: &Value, current: std::option::Option<&Option>) -> laravel::Result<OptionDraft> {
    let name = match body.get("name") {
        Some(Value::String(s)) => rules::clean_name(s).map_err(|m| invalid("name", m))?,
        Some(_) => return Err(invalid("name", "Tên phải là chuỗi.")),
        None => match current {
            Some(o) => o.name.clone(),
            None => return Err(invalid("name", "Tên là bắt buộc.")),
        },
    };

    let price_delta = i64_field(body, "price_delta")?.unwrap_or_else(|| current.map_or(0, |o| o.price_delta));
    let price_delta = rules::clean_price_delta(price_delta).map_err(|m| invalid("price_delta", m))?;
    let sold_out = bool_field(body, "sold_out")?.unwrap_or_else(|| current.is_some_and(|o| o.sold_out));

    Ok(OptionDraft {
        name,
        price_delta,
        sold_out,
    })
}

async fn list_groups() -> laravel::Result<Vec<OptionGroup>> {
    let rows = db::query!(
        "SELECT id, name, min_select, max_select, sort FROM option_groups \
         WHERE deleted_at IS NULL ORDER BY sort, id"
    )
    .select()
    .await?;
    let mut groups = Vec::with_capacity(rows.len());
    for row in &rows {
        groups.push(group_from_row(row).await?);
    }
    Ok(groups)
}

/// GET /menu/option-groups
pub async fn index() -> laravel::Result<Json<Vec<OptionGroup>>> {
    Ok(Json(list_groups().await?))
}

/// GET /menu/option-groups/{id}
pub async fn show(Params(id): Params<i64>) -> laravel::Result<Json<OptionGroup>> {
    Ok(Json(find_group(id).await?))
}

/// POST /menu/option-groups
pub async fn store(
    Authenticated(user): Authenticated<User>,
    Json(body): Json<Value>,
) -> laravel::Result<(StatusCode, Json<OptionGroup>)> {
    let draft = merge_group(&body, None)?;
    let next = db::query!("SELECT COALESCE(MAX(sort), 0) + 1 FROM option_groups WHERE deleted_at IS NULL")
        .scalar::<i64>()
        .await?
        .unwrap_or(1);

    db::query!(
        "INSERT INTO option_groups (name, min_select, max_select, sort) \
         VALUES ({draft.name}, {draft.min_select}, {draft.max_select}, {next})"
    )
    .insert()
    .await?;

    let id = db::query!("SELECT MAX(id) FROM option_groups WHERE deleted_at IS NULL")
        .scalar::<i64>()
        .await?
        .unwrap_or_default();
    let created = find_group(id).await?;

    audit::record(
        AuditEntry::new("option_group.create", "option_group")
            .user(user.id)
            .entity_id(created.id)
            .after(json!(created)),
    )
    .await?;
    Ok((StatusCode::CREATED, Json(created)))
}

/// PUT /menu/option-groups/{id}
pub async fn update(
    Authenticated(user): Authenticated<User>,
    Params(id): Params<i64>,
    Json(body): Json<Value>,
) -> laravel::Result<Json<OptionGroup>> {
    let before = find_group(id).await?;
    let draft = merge_group(&body, Some(&before))?;

    db::query!(
        "UPDATE option_groups SET name = {draft.name}, min_select = {draft.min_select}, \
         max_select = {draft.max_select}, updated_at = CURRENT_TIMESTAMP WHERE id = {id}"
    )
    .update()
    .await?;

    let after = find_group(id).await?;
    audit::record(
        AuditEntry::new("option_group.update", "option_group")
            .user(user.id)
            .entity_id(id)
            .before(json!(before))
            .after(json!(after)),
    )
    .await?;
    Ok(Json(after))
}

/// DELETE /menu/option-groups/{id} — xóa mềm nhóm và toàn bộ lựa chọn bên trong.
pub async fn destroy(Authenticated(user): Authenticated<User>, Params(id): Params<i64>) -> laravel::Result<StatusCode> {
    let before = find_group(id).await?;

    db::query!("UPDATE options SET deleted_at = CURRENT_TIMESTAMP WHERE group_id = {id} AND deleted_at IS NULL")
        .update()
        .await?;
    db::query!("UPDATE option_groups SET deleted_at = CURRENT_TIMESTAMP WHERE id = {id}")
        .update()
        .await?;

    audit::record(
        AuditEntry::new("option_group.delete", "option_group")
            .user(user.id)
            .entity_id(id)
            .before(json!(before)),
    )
    .await?;
    Ok(StatusCode::NO_CONTENT)
}

/// POST /menu/option-groups/{group}/options
pub async fn option_store(
    Authenticated(user): Authenticated<User>,
    Params(group_param): Params<GroupParam>,
    Json(body): Json<Value>,
) -> laravel::Result<(StatusCode, Json<Option>)> {
    let group_id = group_param.group;
    find_group(group_id).await?; // 404 nếu nhóm không tồn tại/đã xóa
    let draft = merge_option(&body, None)?;
    let next =
        db::query!("SELECT COALESCE(MAX(sort), 0) + 1 FROM options WHERE group_id = {group_id} AND deleted_at IS NULL")
            .scalar::<i64>()
            .await?
            .unwrap_or(1);

    db::query!(
        "INSERT INTO options (group_id, name, price_delta, sold_out, sort) \
         VALUES ({group_id}, {draft.name}, {draft.price_delta}, {draft.sold_out}, {next})"
    )
    .insert()
    .await?;

    let id = db::query!("SELECT MAX(id) FROM options WHERE group_id = {group_id} AND deleted_at IS NULL")
        .scalar::<i64>()
        .await?
        .unwrap_or_default();
    let created = find_option(group_id, id).await?;

    audit::record(
        AuditEntry::new("option.create", "option")
            .user(user.id)
            .entity_id(created.id)
            .after(json!(created)),
    )
    .await?;
    Ok((StatusCode::CREATED, Json(created)))
}

/// PUT /menu/option-groups/{group}/options/{id}
pub async fn option_update(
    Authenticated(user): Authenticated<User>,
    Params(group_param): Params<GroupParam>,
    Params(option_param): Params<OptionParam>,
    Json(body): Json<Value>,
) -> laravel::Result<Json<Option>> {
    let (group_id, id) = (group_param.group, option_param.id);
    let before = find_option(group_id, id).await?;
    let draft = merge_option(&body, Some(&before))?;

    db::query!(
        "UPDATE options SET name = {draft.name}, price_delta = {draft.price_delta}, \
         sold_out = {draft.sold_out}, updated_at = CURRENT_TIMESTAMP WHERE id = {id}"
    )
    .update()
    .await?;

    let after = find_option(group_id, id).await?;
    audit::record(
        AuditEntry::new("option.update", "option")
            .user(user.id)
            .entity_id(id)
            .before(json!(before))
            .after(json!(after)),
    )
    .await?;
    Ok(Json(after))
}

/// POST /menu/option-groups/{group}/options/reorder — `{ "ids": [...] }` toàn bộ lựa chọn chưa xóa trong nhóm.
pub async fn option_reorder(
    Authenticated(user): Authenticated<User>,
    Params(group_param): Params<GroupParam>,
    Json(body): Json<Value>,
) -> laravel::Result<Json<Vec<Option>>> {
    let group_id = group_param.group;
    find_group(group_id).await?;
    let ids: std::option::Option<Vec<i64>> = body
        .get("ids")
        .and_then(Value::as_array)
        .and_then(|items| items.iter().map(Value::as_i64).collect());
    let ids = ids.ok_or_else(|| invalid("ids", "Danh sách lựa chọn phải là mảng số."))?;

    let before = list_options(group_id).await?;
    let existing: Vec<i64> = before.iter().map(|o| o.id).collect();
    crate::services::menu_items::check_order(&ids, &existing).map_err(|m| invalid("ids", m))?;

    for (index, id) in ids.iter().enumerate() {
        let sort = index as i64 + 1;
        db::query!("UPDATE options SET sort = {sort}, updated_at = CURRENT_TIMESTAMP WHERE id = {id}")
            .update()
            .await?;
    }

    let after = list_options(group_id).await?;
    audit::record(
        AuditEntry::new("option.reorder", "option")
            .user(user.id)
            .entity_id(group_id)
            .before(json!(before))
            .after(json!(after)),
    )
    .await?;
    Ok(Json(after))
}

/// DELETE /menu/option-groups/{group}/options/{id}
pub async fn option_destroy(
    Authenticated(user): Authenticated<User>,
    Params(group_param): Params<GroupParam>,
    Params(option_param): Params<OptionParam>,
) -> laravel::Result<StatusCode> {
    let (group_id, id) = (group_param.group, option_param.id);
    let before = find_option(group_id, id).await?;

    db::query!("UPDATE options SET deleted_at = CURRENT_TIMESTAMP WHERE id = {id}")
        .update()
        .await?;

    audit::record(
        AuditEntry::new("option.delete", "option")
            .user(user.id)
            .entity_id(id)
            .before(json!(before)),
    )
    .await?;
    Ok(StatusCode::NO_CONTENT)
}

//! Gắn/bỏ/sắp nhóm tùy chọn dùng chung vào món (C-11), chỉ Owner.
use laravel::auth::Authenticated;
use laravel::db;
use laravel::prelude::*;
use laravel::validation::InvalidInput;
use serde::Deserialize;
use serde_json::{Value, json};

use super::option_groups::{OptionGroup, find_group, group_from_row};
use crate::audit::{self, AuditEntry};
use crate::http::error::ApiError;
use crate::models::User;
use crate::services::menu_items;

#[derive(Deserialize)]
pub struct ItemParam {
    id: i64,
}

#[derive(Deserialize)]
pub struct GroupParam {
    group: i64,
}

fn invalid(field: &str, message: &str) -> laravel::Error {
    laravel::Error::new(422, InvalidInput::new().with(field, message))
}

async fn ensure_item(id: i64) -> laravel::Result<()> {
    match menu_items::find(id).await? {
        Some(_) => Ok(()),
        None => Err(ApiError::not_found("Không tìm thấy món.")),
    }
}

/// Nhóm (chưa xóa) đang gắn vào món; `sort` là thứ tự trong món.
async fn list_for_item(item_id: i64) -> laravel::Result<Vec<OptionGroup>> {
    let rows = db::query!(
        "SELECT g.id, g.name, g.min_select, g.max_select, i.sort AS sort FROM item_option_groups i \
         JOIN option_groups g ON g.id = i.group_id \
         WHERE i.item_id = {item_id} AND g.deleted_at IS NULL ORDER BY i.sort, g.id"
    )
    .select()
    .await?;
    let mut groups = Vec::with_capacity(rows.len());
    for row in &rows {
        groups.push(group_from_row(row).await?);
    }
    Ok(groups)
}

/// GET /menu/items/{id}/option-groups
pub async fn index(Params(p): Params<ItemParam>) -> laravel::Result<Json<Vec<OptionGroup>>> {
    ensure_item(p.id).await?;
    Ok(Json(list_for_item(p.id).await?))
}

/// POST /menu/items/{id}/option-groups — `{ "group_id": n }`, thêm vào cuối; đã gắn rồi → 409.
pub async fn attach(
    Authenticated(user): Authenticated<User>,
    Params(p): Params<ItemParam>,
    Json(body): Json<Value>,
) -> laravel::Result<(StatusCode, Json<Vec<OptionGroup>>)> {
    let item_id = p.id;
    ensure_item(item_id).await?;
    let group_id = body
        .get("group_id")
        .and_then(Value::as_i64)
        .ok_or_else(|| invalid("group_id", "Mã nhóm tùy chọn là bắt buộc (số nguyên)."))?;
    find_group(group_id).await?; // 404 nếu nhóm không tồn tại/đã xóa

    let taken =
        db::query!("SELECT COUNT(*) FROM item_option_groups WHERE item_id = {item_id} AND group_id = {group_id}")
            .scalar::<i64>()
            .await?
            .unwrap_or(0);
    if taken > 0 {
        return Err(ApiError::conflict("Nhóm tùy chọn đã được gắn vào món này."));
    }
    let next = db::query!("SELECT COALESCE(MAX(sort), 0) + 1 FROM item_option_groups WHERE item_id = {item_id}")
        .scalar::<i64>()
        .await?
        .unwrap_or(1);
    db::query!("INSERT INTO item_option_groups (item_id, group_id, sort) VALUES ({item_id}, {group_id}, {next})")
        .insert()
        .await?;

    audit::record(
        AuditEntry::new("item_option_group.attach", "menu_item")
            .user(user.id)
            .entity_id(item_id)
            .after(json!({"group_id": group_id})),
    )
    .await?;
    Ok((StatusCode::CREATED, Json(list_for_item(item_id).await?)))
}

/// DELETE /menu/items/{id}/option-groups/{group} — bỏ gắn (nhóm vẫn còn để món khác dùng).
pub async fn detach(
    Authenticated(user): Authenticated<User>,
    Params(p): Params<ItemParam>,
    Params(g): Params<GroupParam>,
) -> laravel::Result<StatusCode> {
    let (item_id, group_id) = (p.id, g.group);
    ensure_item(item_id).await?;
    let removed = db::query!("DELETE FROM item_option_groups WHERE item_id = {item_id} AND group_id = {group_id}")
        .delete()
        .await?;
    if removed == 0 {
        return Err(ApiError::not_found("Nhóm tùy chọn chưa được gắn vào món này."));
    }
    audit::record(
        AuditEntry::new("item_option_group.detach", "menu_item")
            .user(user.id)
            .entity_id(item_id)
            .before(json!({"group_id": group_id})),
    )
    .await?;
    Ok(StatusCode::NO_CONTENT)
}

/// POST /menu/items/{id}/option-groups/reorder — `{ "ids": [...] }` đủ mọi nhóm đang gắn (chưa xóa).
pub async fn reorder(
    Authenticated(user): Authenticated<User>,
    Params(p): Params<ItemParam>,
    Json(body): Json<Value>,
) -> laravel::Result<Json<Vec<OptionGroup>>> {
    let item_id = p.id;
    ensure_item(item_id).await?;
    let ids: Option<Vec<i64>> = body
        .get("ids")
        .and_then(Value::as_array)
        .and_then(|items| items.iter().map(Value::as_i64).collect());
    let ids = ids.ok_or_else(|| invalid("ids", "Danh sách nhóm phải là mảng số."))?;

    let before = list_for_item(item_id).await?;
    let existing: Vec<i64> = before.iter().map(|g| g.id()).collect();
    menu_items::check_order(&ids, &existing).map_err(|m| invalid("ids", m))?;

    for (index, group_id) in ids.iter().enumerate() {
        let sort = index as i64 + 1;
        db::query!(
            "UPDATE item_option_groups SET sort = {sort}, updated_at = CURRENT_TIMESTAMP \
             WHERE item_id = {item_id} AND group_id = {group_id}"
        )
        .update()
        .await?;
    }

    let after = list_for_item(item_id).await?;
    audit::record(
        AuditEntry::new("item_option_group.reorder", "menu_item")
            .user(user.id)
            .entity_id(item_id)
            .before(json!(before))
            .after(json!(after)),
    )
    .await?;
    Ok(Json(after))
}

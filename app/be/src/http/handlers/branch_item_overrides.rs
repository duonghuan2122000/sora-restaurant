//! Ghi đè theo chi nhánh (E-01): bật/tắt bán món của menu chung tại một chi nhánh.
//! Quyền chi nhánh đã kiểm bởi `require_branch`; Owner + Manager (Manager chỉ chi nhánh được giao).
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

#[derive(Serialize, Clone)]
pub struct ItemOverride {
    branch_id: i64,
    item_id: i64,
    enabled: bool,
}

#[derive(Deserialize)]
pub struct ItemParam {
    item: i64,
}

fn from_row(row: &laravel::db::AnyRow, branch: i64) -> laravel::Result<ItemOverride> {
    Ok(ItemOverride {
        branch_id: branch,
        item_id: row.try_get("item_id")?,
        enabled: row.try_get("enabled")?,
    })
}

async fn find(branch: i64, item: i64) -> laravel::Result<Option<ItemOverride>> {
    let row = db::query!(
        "SELECT item_id, enabled FROM branch_item_overrides WHERE branch_id = {branch} AND item_id = {item}"
    )
    .select_one()
    .await?;
    row.map(|row| from_row(&row, branch)).transpose()
}

/// Món còn tồn tại và thuộc menu chung (món riêng chi nhánh do làn P quản lý).
async fn ensure_shared_item(item: i64) -> laravel::Result<()> {
    let count =
        db::query!("SELECT COUNT(*) FROM menu_items WHERE id = {item} AND deleted_at IS NULL AND branch_id IS NULL")
            .scalar::<i64>()
            .await?
            .unwrap_or(0);
    if count == 0 {
        return Err(ApiError::not_found("Không tìm thấy món."));
    }
    Ok(())
}

/// GET /branches/{branch}/item-overrides — các món đã được ghi đè tại chi nhánh.
pub async fn index(Params(param): Params<BranchParam>) -> laravel::Result<Json<Vec<ItemOverride>>> {
    let branch = param.branch;
    let rows =
        db::query!("SELECT item_id, enabled FROM branch_item_overrides WHERE branch_id = {branch} ORDER BY item_id")
            .select()
            .await?;
    Ok(Json(
        rows.iter()
            .map(|row| from_row(row, branch))
            .collect::<laravel::Result<_>>()?,
    ))
}

/// PUT /branches/{branch}/item-overrides/{item} — body `{ "enabled": true|false }`.
pub async fn update(
    Authenticated(user): Authenticated<User>,
    Params(branch_param): Params<BranchParam>,
    Params(item_param): Params<ItemParam>,
    Json(body): Json<Value>,
) -> laravel::Result<Json<ItemOverride>> {
    let (branch, item) = (branch_param.branch, item_param.item);
    let Some(enabled) = body.get("enabled").and_then(Value::as_bool) else {
        return Err(laravel::Error::new(
            422,
            InvalidInput::new().with("enabled", "Trạng thái bán phải là true hoặc false."),
        ));
    };
    ensure_shared_item(item).await?;
    let before = find(branch, item).await?;

    if before.is_some() {
        db::query!(
            "UPDATE branch_item_overrides SET enabled = {enabled}, updated_at = CURRENT_TIMESTAMP \
             WHERE branch_id = {branch} AND item_id = {item}"
        )
        .update()
        .await?;
    } else {
        db::query!(
            "INSERT INTO branch_item_overrides (branch_id, item_id, enabled, created_at, updated_at) \
             VALUES ({branch}, {item}, {enabled}, NOW(), NOW())"
        )
        .insert()
        .await?;
    }

    let after = find(branch, item).await?.expect("vừa ghi đè");
    audit::record(
        AuditEntry::new("branch_item.sale", "menu_item")
            .user(user.id)
            .branch(branch)
            .entity_id(item)
            .before(json!(before))
            .after(json!(after)),
    )
    .await?;
    Ok(Json(after))
}

//! Giá riêng của món theo chi nhánh (E-03). Owner + Manager; quyền chi nhánh đã kiểm bởi `require_branch`.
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
use crate::services::menu_items as rules;

#[derive(Serialize)]
pub struct ItemPrice {
    branch_id: i64,
    item_id: i64,
    price: Option<i64>,
    base_price: i64,
}

#[derive(Deserialize)]
pub struct ItemParam {
    item: i64,
}

/// GET /branches/{branch}/item-prices — các món đang dùng giá riêng tại chi nhánh.
pub async fn index(Params(param): Params<BranchParam>) -> laravel::Result<Json<Vec<ItemPrice>>> {
    let branch = param.branch;
    let rows = db::query!(
        "SELECT o.item_id, o.price, m.price AS base_price FROM branch_item_overrides o \
         JOIN menu_items m ON m.id = o.item_id \
         WHERE o.branch_id = {branch} AND o.price IS NOT NULL AND m.deleted_at IS NULL ORDER BY o.item_id"
    )
    .select()
    .await?;
    Ok(Json(
        rows.iter()
            .map(|row| {
                Ok(ItemPrice {
                    branch_id: branch,
                    item_id: row.try_get("item_id")?,
                    price: row.try_get("price")?,
                    base_price: row.try_get("base_price")?,
                })
            })
            .collect::<laravel::Result<_>>()?,
    ))
}

/// Giá chung của món chung còn tồn tại; 404 nếu không có.
async fn base_price(item: i64) -> laravel::Result<i64> {
    db::query!("SELECT price FROM menu_items WHERE id = {item} AND deleted_at IS NULL AND branch_id IS NULL")
        .scalar::<i64>()
        .await?
        .ok_or_else(|| ApiError::not_found("Không tìm thấy món."))
}

async fn current(branch: i64, item: i64) -> laravel::Result<Option<i64>> {
    db::query!("SELECT price FROM branch_item_overrides WHERE branch_id = {branch} AND item_id = {item}")
        .scalar::<i64>()
        .await
}

async fn log(user: i64, branch: i64, item: i64, before: Option<i64>, after: Option<i64>) -> laravel::Result<()> {
    audit::record(
        AuditEntry::new("branch_item.price", "menu_item")
            .user(user)
            .branch(branch)
            .entity_id(item)
            .before(json!({ "price": before }))
            .after(json!({ "price": after })),
    )
    .await
}

/// PUT /branches/{branch}/item-prices/{item} — body `{ "price": int }`.
pub async fn update(
    Authenticated(user): Authenticated<User>,
    Params(branch_param): Params<BranchParam>,
    Params(item_param): Params<ItemParam>,
    Json(body): Json<Value>,
) -> laravel::Result<Json<ItemPrice>> {
    let (branch, item) = (branch_param.branch, item_param.item);
    let invalid = |m: &str| laravel::Error::new(422, InvalidInput::new().with("price", m));
    let Some(raw) = body.get("price").and_then(Value::as_i64) else {
        return Err(invalid("Giá riêng phải là số nguyên không âm."));
    };
    let price = rules::round_price(raw).map_err(invalid)?;
    let base = base_price(item).await?;
    let exists =
        db::query!("SELECT COUNT(*) FROM branch_item_overrides WHERE branch_id = {branch} AND item_id = {item}")
            .scalar::<i64>()
            .await?
            .unwrap_or(0);
    let before = current(branch, item).await?;

    if exists > 0 {
        db::query!(
            "UPDATE branch_item_overrides SET price = {price}, updated_at = CURRENT_TIMESTAMP \
             WHERE branch_id = {branch} AND item_id = {item}"
        )
        .update()
        .await?;
    } else {
        db::query!(
            "INSERT INTO branch_item_overrides (branch_id, item_id, price, created_at, updated_at) \
             VALUES ({branch}, {item}, {price}, NOW(), NOW())"
        )
        .insert()
        .await?;
    }
    rules::record_price_change(item, Some(branch), before.or(Some(base)), price, user.id).await?;
    log(user.id, branch, item, before, Some(price)).await?;
    Ok(Json(ItemPrice {
        branch_id: branch,
        item_id: item,
        price: Some(price),
        base_price: base,
    }))
}

/// DELETE /branches/{branch}/item-prices/{item} — Trở về giá chung (price = NULL).
pub async fn destroy(
    Authenticated(user): Authenticated<User>,
    Params(branch_param): Params<BranchParam>,
    Params(item_param): Params<ItemParam>,
) -> laravel::Result<Json<ItemPrice>> {
    let (branch, item) = (branch_param.branch, item_param.item);
    let base = base_price(item).await?;
    let before = current(branch, item).await?;
    if before.is_some() {
        db::query!(
            "UPDATE branch_item_overrides SET price = NULL, updated_at = CURRENT_TIMESTAMP \
             WHERE branch_id = {branch} AND item_id = {item}"
        )
        .update()
        .await?;
        rules::record_price_change(item, Some(branch), before, base, user.id).await?;
        log(user.id, branch, item, before, None).await?;
    }
    Ok(Json(ItemPrice {
        branch_id: branch,
        item_id: item,
        price: None,
        base_price: base,
    }))
}

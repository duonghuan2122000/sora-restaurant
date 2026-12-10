//! Đổi giá chung kèm chi nhánh giữ giá riêng (Q-03, BR-13). Chỉ Owner.
use laravel::auth::Authenticated;
use laravel::db;
use laravel::prelude::*;
use laravel::validation::InvalidInput;
use serde::Serialize;
use serde_json::{Value, json};

use super::menu_items::{self, Item};
use crate::audit::{self, AuditEntry};
use crate::models::User;
use crate::services::menu_items as rules;

#[derive(Serialize)]
pub struct BranchPrice {
    branch_id: i64,
    branch_name: String,
    price: i64,
}

#[derive(Serialize)]
pub struct BasePriceChange {
    item: Item,
    kept_branches: Vec<BranchPrice>,
    overridden_branches: Vec<BranchPrice>,
}

async fn holders(item: i64) -> laravel::Result<Vec<BranchPrice>> {
    let rows = db::query!(
        "SELECT o.branch_id, b.name, o.price FROM branch_item_overrides o JOIN branches b ON b.id = o.branch_id \
         WHERE o.item_id = {item} AND o.price IS NOT NULL ORDER BY o.branch_id"
    )
    .select()
    .await?;
    rows.iter()
        .map(|row| {
            Ok(BranchPrice {
                branch_id: row.try_get("branch_id")?,
                branch_name: row.try_get("name")?,
                price: row.try_get("price")?,
            })
        })
        .collect()
}

/// GET /menu/items/{id}/price-overrides — chi nhánh đang giữ giá riêng của món.
pub async fn overrides(Params(id): Params<i64>) -> laravel::Result<Json<Vec<BranchPrice>>> {
    menu_items::find(id).await?;
    Ok(Json(holders(id).await?))
}

/// PUT /menu/items/{id}/base-price — body `{ "price": int, "override_branches": bool }`.
pub async fn update_base(
    Authenticated(user): Authenticated<User>,
    Params(id): Params<i64>,
    Json(body): Json<Value>,
) -> laravel::Result<Json<BasePriceChange>> {
    let invalid = |m: &str| laravel::Error::new(422, InvalidInput::new().with("price", m));
    let before = menu_items::find(id).await?;
    let Some(raw) = body.get("price").and_then(Value::as_i64) else {
        return Err(invalid("Giá phải là số nguyên không âm."));
    };
    let price = rules::round_price(raw).map_err(invalid)?;
    let override_branches = body.get("override_branches").and_then(Value::as_bool).unwrap_or(false);
    if let Some(compare) = before.compare_price {
        rules::check_compare(price, Some(compare)).map_err(invalid)?;
    }

    db::query!("UPDATE menu_items SET price = {price}, updated_at = CURRENT_TIMESTAMP WHERE id = {id}")
        .update()
        .await?;
    rules::record_price_change(id, None, Some(before.price), price, user.id).await?;

    let held = holders(id).await?;
    let (kept_branches, overridden_branches) = if override_branches {
        for b in &held {
            let branch = b.branch_id;
            let affected = db::query!(
                "UPDATE branch_item_overrides SET price = NULL, updated_at = CURRENT_TIMESTAMP \
                 WHERE branch_id = {branch} AND item_id = {id} AND price IS NOT NULL"
            )
            .update()
            .await?;
            if affected >= 1 {
                rules::record_price_change(id, Some(branch), Some(b.price), price, user.id).await?;
            }
        }
        (vec![], held)
    } else {
        (held, vec![])
    };

    let after = menu_items::find(id).await?;
    audit::record(
        AuditEntry::new("menu_item.base_price", "menu_item")
            .user(user.id)
            .entity_id(id)
            .before(json!({ "price": before.price }))
            .after(json!({ "price": price, "override_branches": override_branches })),
    )
    .await?;
    Ok(Json(BasePriceChange {
        item: after,
        kept_branches,
        overridden_branches,
    }))
}

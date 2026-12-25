//! Đổi giá chung kèm chi nhánh giữ giá riêng (Q-03, BR-13) và sửa giá hàng loạt (Q-05). Chỉ Owner.
//! Lịch sử giá (Q-07): Owner + Manager.
use laravel::auth::Authenticated;
use laravel::db;
use laravel::prelude::*;
use laravel::time::Timestamp;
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

#[derive(Serialize)]
pub struct PriceHistoryEntry {
    id: i64,
    branch_id: Option<i64>,
    branch_name: Option<String>,
    old_price: i64,
    new_price: i64,
    changed_by: String,
    changed_at: Timestamp,
}

#[derive(Serialize)]
pub struct PriceHistoryList {
    items: Vec<PriceHistoryEntry>,
}

/// GET /menu-items/{id}/price-history (Q-07) — lịch sử đổi giá chung + riêng chi nhánh của món,
/// mới nhất trước. Owner/Manager xem toàn bộ, không giới hạn theo chi nhánh được giao (BR mục 4.5).
pub async fn history(Params(id): Params<i64>) -> laravel::Result<Json<PriceHistoryList>> {
    menu_items::find(id).await?;
    let rows = db::query!(
        "SELECT ph.id, ph.branch_id, b.name AS branch_name, ph.old_price, ph.new_price, u.name AS changed_by, \
         ph.changed_at FROM price_history ph LEFT JOIN branches b ON b.id = ph.branch_id \
         JOIN users u ON u.id = ph.changed_by WHERE ph.item_id = {id} ORDER BY ph.changed_at DESC, ph.id DESC"
    )
    .select()
    .await?;
    let items = rows
        .iter()
        .map(|r| {
            Ok(PriceHistoryEntry {
                id: r.try_get("id")?,
                branch_id: r.try_get("branch_id")?,
                branch_name: r.try_get("branch_name")?,
                old_price: r.try_get("old_price")?,
                new_price: r.try_get("new_price")?,
                changed_by: r.try_get("changed_by")?,
                changed_at: r.try_get("changed_at")?,
            })
        })
        .collect::<laravel::Result<Vec<_>>>()?;
    Ok(Json(PriceHistoryList { items }))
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

#[derive(Serialize)]
pub struct BulkRow {
    item_id: i64,
    name: String,
    old_price: i64,
    new_price: i64,
    /// Số chi nhánh đang giữ giá riêng (không bị đổi, BR-13).
    kept_branches: i64,
}

#[derive(Serialize)]
pub struct BulkSkip {
    item_id: i64,
    name: String,
    reason: &'static str,
}

#[derive(Serialize)]
pub struct BulkResult {
    applied: bool,
    changes: Vec<BulkRow>,
    skipped: Vec<BulkSkip>,
}

/// Giá mới = giá cũ ± %/số tiền, rồi làm tròn theo `PRICE_STEP`. Âm hoặc tràn số → lỗi.
fn bulk_price(old: i64, percent: bool, value: f64) -> Result<i64, &'static str> {
    let raw = if percent {
        old as f64 * (1.0 + value / 100.0)
    } else {
        old as f64 + value
    };
    if !raw.is_finite() || raw < 0.0 || raw > 1e15 {
        return Err("Giá mới không hợp lệ.");
    }
    rules::round_price(raw.round() as i64)
}

/// POST /menu/items/bulk-price — body `{ mode: "percent"|"amount", value, scope: "all"|"category"|"items",
/// category_id?, item_ids?, apply? }`. `apply` mặc định false = chỉ xem trước. Giá riêng chi nhánh được giữ.
pub async fn bulk(
    Authenticated(user): Authenticated<User>,
    Json(body): Json<Value>,
) -> laravel::Result<Json<BulkResult>> {
    let invalid = |f: &str, m: &str| laravel::Error::new(422, InvalidInput::new().with(f, m));
    let percent = match body.get("mode").and_then(Value::as_str) {
        Some("percent") => true,
        Some("amount") => false,
        _ => return Err(invalid("mode", "Chế độ phải là percent hoặc amount.")),
    };
    let Some(value) = body.get("value").and_then(Value::as_f64).filter(|v| v.is_finite()) else {
        return Err(invalid("value", "Giá trị phải là số."));
    };
    if !percent && value.fract() != 0.0 {
        return Err(invalid("value", "Số tiền phải là số nguyên."));
    }
    let ids: Option<Vec<i64>> = body
        .get("item_ids")
        .and_then(Value::as_array)
        .map(|a| a.iter().filter_map(Value::as_i64).collect());
    let category = body.get("category_id").and_then(Value::as_i64);
    match body.get("scope").and_then(Value::as_str) {
        Some("all") => {}
        Some("category") if category.is_some() => {}
        Some("items") if ids.as_ref().is_some_and(|v| !v.is_empty()) => {}
        _ => {
            return Err(invalid(
                "scope",
                "Phạm vi không hợp lệ (all, category + category_id, items + item_ids).",
            ));
        }
    }
    let scope = body["scope"].as_str().unwrap_or_default();
    let apply = body.get("apply").and_then(Value::as_bool).unwrap_or(false);

    let rows = db::query!(
        "SELECT id, category_id, name, price, compare_price, \
         (SELECT COUNT(*) FROM branch_item_overrides o WHERE o.item_id = menu_items.id AND o.price IS NOT NULL) AS kept \
         FROM menu_items WHERE deleted_at IS NULL AND branch_id IS NULL ORDER BY id"
    )
    .select()
    .await?;
    let (mut changes, mut skipped) = (vec![], vec![]);
    for row in &rows {
        let id: i64 = row.try_get("id")?;
        let in_scope = match scope {
            "category" => row.try_get::<i64>("category_id")? == category.unwrap_or_default(),
            "items" => ids.as_ref().is_some_and(|v| v.contains(&id)),
            _ => true,
        };
        if !in_scope {
            continue;
        }
        let name: String = row.try_get("name")?;
        let old: i64 = row.try_get("price")?;
        let compare: Option<i64> = row.try_get("compare_price")?;
        let new = match bulk_price(old, percent, value) {
            Ok(n) => n,
            Err(_) => {
                skipped.push(BulkSkip {
                    item_id: id,
                    name,
                    reason: "Giá mới không hợp lệ.",
                });
                continue;
            }
        };
        if rules::check_compare(new, compare).is_err() {
            skipped.push(BulkSkip {
                item_id: id,
                name,
                reason: "Giá mới không nhỏ hơn giá gốc.",
            });
        } else if new != old {
            changes.push(BulkRow {
                item_id: id,
                name,
                old_price: old,
                new_price: new,
                kept_branches: row.try_get("kept")?,
            });
        }
    }

    if apply {
        for c in &changes {
            let (id, price) = (c.item_id, c.new_price);
            db::query!("UPDATE menu_items SET price = {price}, updated_at = CURRENT_TIMESTAMP WHERE id = {id}")
                .update()
                .await?;
            rules::record_price_change(id, None, Some(c.old_price), price, user.id).await?;
        }
        audit::record(
            AuditEntry::new("menu_item.bulk_price", "menu_item")
                .user(user.id)
                .after(json!({ "mode": body["mode"], "value": value, "scope": scope, "changed": changes.len() })),
        )
        .await?;
    }
    Ok(Json(BulkResult {
        applied: apply,
        changes,
        skipped,
    }))
}

#[cfg(test)]
mod tests {
    use super::bulk_price;

    #[test]
    fn gia_hang_loat() {
        assert_eq!(bulk_price(50_000, true, 10.0), Ok(55_000));
        assert_eq!(bulk_price(45_000, true, 10.0), Ok(50_000)); // 49.500 làm tròn nửa lên
        assert_eq!(bulk_price(50_000, false, -5_000.0), Ok(45_000));
        assert_eq!(bulk_price(50_000, true, -100.0), Ok(0));
        assert!(bulk_price(50_000, true, -150.0).is_err());
        assert!(bulk_price(1_000, false, -2_000.0).is_err());
    }
}

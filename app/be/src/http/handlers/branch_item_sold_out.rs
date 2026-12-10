//! Trạng thái Tạm hết của món theo chi nhánh (E-05). Owner, Manager, Staff, Kitchen đều được gọi;
//! quyền chi nhánh đã kiểm bởi `require_branch`.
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

#[derive(Serialize)]
pub struct SoldOut {
    branch_id: i64,
    item_id: i64,
    sold_out: bool,
    reopen_next_day: bool,
}

#[derive(Deserialize)]
pub struct ItemParam {
    item: i64,
}

/// GET /branches/{branch}/sold-out — các món đang Tạm hết tại chi nhánh.
pub async fn index(Params(param): Params<BranchParam>) -> laravel::Result<Json<Vec<SoldOut>>> {
    let branch = param.branch;
    let rows = db::query!(
        "SELECT item_id, reopen_next_day FROM branch_item_overrides WHERE branch_id = {branch} AND sold_out = 1 ORDER BY item_id"
    )
    .select()
    .await?;
    Ok(Json(
        rows.iter()
            .map(|row| {
                Ok(SoldOut {
                    branch_id: branch,
                    item_id: row.try_get("item_id")?,
                    sold_out: true,
                    reopen_next_day: row.try_get("reopen_next_day")?,
                })
            })
            .collect::<laravel::Result<_>>()?,
    ))
}

/// PUT /branches/{branch}/sold-out/{item} — body `{ "sold_out": true|false }`.
pub async fn update(
    Authenticated(user): Authenticated<User>,
    Params(branch_param): Params<BranchParam>,
    Params(item_param): Params<ItemParam>,
    Json(body): Json<Value>,
) -> laravel::Result<Json<SoldOut>> {
    let (branch, item) = (branch_param.branch, item_param.item);
    let Some(sold_out) = body.get("sold_out").and_then(Value::as_bool) else {
        return Err(laravel::Error::new(
            422,
            InvalidInput::new().with("sold_out", "Trạng thái Tạm hết phải là true hoặc false."),
        ));
    };
    // Cờ chỉ có nghĩa khi đang Tạm hết; mở bán lại thủ công thì xóa cờ.
    let reopen = sold_out && body.get("reopen_next_day").and_then(Value::as_bool).unwrap_or(false);
    let exists =
        db::query!("SELECT COUNT(*) FROM menu_items WHERE id = {item} AND deleted_at IS NULL AND branch_id IS NULL")
            .scalar::<i64>()
            .await?
            .unwrap_or(0);
    if exists == 0 {
        return Err(ApiError::not_found("Không tìm thấy món."));
    }
    let before =
        db::query!("SELECT sold_out FROM branch_item_overrides WHERE branch_id = {branch} AND item_id = {item}")
            .scalar::<bool>()
            .await?;

    if before.is_some() {
        db::query!(
            "UPDATE branch_item_overrides SET sold_out = {sold_out}, reopen_next_day = {reopen}, updated_at = CURRENT_TIMESTAMP \
             WHERE branch_id = {branch} AND item_id = {item}"
        )
        .update()
        .await?;
    } else {
        db::query!(
            "INSERT INTO branch_item_overrides (branch_id, item_id, sold_out, reopen_next_day, created_at, updated_at) \
             VALUES ({branch}, {item}, {sold_out}, {reopen}, NOW(), NOW())"
        )
        .insert()
        .await?;
    }

    audit::record(
        AuditEntry::new("branch_item.sold_out", "menu_item")
            .user(user.id)
            .branch(branch)
            .entity_id(item)
            .before(json!({ "sold_out": before.unwrap_or(false) }))
            .after(json!({ "sold_out": sold_out, "reopen_next_day": reopen })),
    )
    .await?;
    Ok(Json(SoldOut {
        branch_id: branch,
        item_id: item,
        sold_out,
        reopen_next_day: reopen,
    }))
}

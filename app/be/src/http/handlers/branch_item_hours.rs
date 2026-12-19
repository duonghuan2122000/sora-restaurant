//! Khung giờ bán riêng của món theo chi nhánh (E-09). Owner + Manager; quyền chi nhánh đã kiểm bởi `require_branch`.
use laravel::auth::Authenticated;
use laravel::db;
use laravel::prelude::*;
use laravel::validation::InvalidInput;
use serde::Deserialize;
use serde_json::{Value, json};

use crate::audit::{self, AuditEntry};
use crate::http::error::ApiError;
use crate::http::middleware::branches::BranchParam;
use crate::models::User;
use crate::services::categories::clean_window;

#[derive(serde::Serialize)]
pub struct ItemHours {
    branch_id: i64,
    item_id: i64,
    time_from: Option<String>,
    time_to: Option<String>,
    base_time_from: Option<String>,
    base_time_to: Option<String>,
}

#[derive(Deserialize)]
pub struct ItemParam {
    item: i64,
}

fn invalid(field: &str, message: &str) -> laravel::Error {
    laravel::Error::new(422, InvalidInput::new().with(field, message))
}

/// Khung giờ gốc của món chung còn tồn tại; 404 nếu không có.
async fn base_hours(item: i64) -> laravel::Result<(Option<String>, Option<String>)> {
    let row = db::query!(
        "SELECT time_from, time_to FROM menu_items WHERE id = {item} AND deleted_at IS NULL AND branch_id IS NULL"
    )
    .select_one()
    .await?;
    let Some(row) = row else {
        return Err(ApiError::not_found("Không tìm thấy món."));
    };
    Ok((row.try_get("time_from")?, row.try_get("time_to")?))
}

async fn current(branch: i64, item: i64) -> laravel::Result<(Option<String>, Option<String>)> {
    let row = db::query!(
        "SELECT time_from, time_to FROM branch_item_overrides WHERE branch_id = {branch} AND item_id = {item}"
    )
    .select_one()
    .await?;
    match row {
        Some(row) => Ok((row.try_get("time_from")?, row.try_get("time_to")?)),
        None => Ok((None, None)),
    }
}

async fn log(
    user: i64,
    branch: i64,
    item: i64,
    before: &(Option<String>, Option<String>),
    after: &(Option<String>, Option<String>),
) -> laravel::Result<()> {
    audit::record(
        AuditEntry::new("branch_item.hours", "menu_item")
            .user(user)
            .branch(branch)
            .entity_id(item)
            .before(json!({ "time_from": before.0, "time_to": before.1 }))
            .after(json!({ "time_from": after.0, "time_to": after.1 })),
    )
    .await
}

/// GET /branches/{branch}/item-hours — các món đang dùng khung giờ riêng tại chi nhánh.
pub async fn index(Params(param): Params<BranchParam>) -> laravel::Result<Json<Vec<ItemHours>>> {
    let branch = param.branch;
    let rows = db::query!(
        "SELECT o.item_id, o.time_from, o.time_to, m.time_from AS base_time_from, m.time_to AS base_time_to \
         FROM branch_item_overrides o JOIN menu_items m ON m.id = o.item_id \
         WHERE o.branch_id = {branch} AND (o.time_from IS NOT NULL OR o.time_to IS NOT NULL) \
         AND m.deleted_at IS NULL ORDER BY o.item_id"
    )
    .select()
    .await?;
    Ok(Json(
        rows.iter()
            .map(|row| {
                Ok(ItemHours {
                    branch_id: branch,
                    item_id: row.try_get("item_id")?,
                    time_from: row.try_get("time_from")?,
                    time_to: row.try_get("time_to")?,
                    base_time_from: row.try_get("base_time_from")?,
                    base_time_to: row.try_get("base_time_to")?,
                })
            })
            .collect::<laravel::Result<_>>()?,
    ))
}

/// PUT /branches/{branch}/item-hours/{item} — body `{ "time_from": "HH:MM", "time_to": "HH:MM" }`.
pub async fn update(
    Authenticated(user): Authenticated<User>,
    Params(branch_param): Params<BranchParam>,
    Params(item_param): Params<ItemParam>,
    Json(body): Json<Value>,
) -> laravel::Result<Json<ItemHours>> {
    let (branch, item) = (branch_param.branch, item_param.item);
    let Some(raw_from) = body.get("time_from") else {
        return Err(invalid("time_from", "Cần nhập giờ bắt đầu."));
    };
    let Some(raw_to) = body.get("time_to") else {
        return Err(invalid("time_to", "Cần nhập giờ kết thúc."));
    };
    let Some(from) = raw_from.as_str() else {
        return Err(invalid("time_from", "Giờ phải là chuỗi HH:MM."));
    };
    let Some(to) = raw_to.as_str() else {
        return Err(invalid("time_to", "Giờ phải là chuỗi HH:MM."));
    };
    let (from, to) = clean_window(Some(from.trim()), Some(to.trim()))
        .map_err(|(f, m)| invalid(f, m))?
        .expect("đủ hai đầu");
    let (base_from, base_to) = base_hours(item).await?;
    let before = current(branch, item).await?;

    // INSERT ... ON DUPLICATE KEY UPDATE (unique key branch_id+item_id, migration E-01): tránh race như E-03.
    db::query!(
        "INSERT INTO branch_item_overrides (branch_id, item_id, time_from, time_to, created_at, updated_at) \
         VALUES ({branch}, {item}, {from}, {to}, NOW(), NOW()) \
         ON DUPLICATE KEY UPDATE time_from = VALUES(time_from), time_to = VALUES(time_to), updated_at = NOW()"
    )
    .insert()
    .await?;
    let after = (Some(from.clone()), Some(to.clone()));
    log(user.id, branch, item, &before, &after).await?;
    Ok(Json(ItemHours {
        branch_id: branch,
        item_id: item,
        time_from: Some(from),
        time_to: Some(to),
        base_time_from: base_from,
        base_time_to: base_to,
    }))
}

/// DELETE /branches/{branch}/item-hours/{item} — Trở về khung giờ chung (đặt cả hai cột NULL).
pub async fn destroy(
    Authenticated(user): Authenticated<User>,
    Params(branch_param): Params<BranchParam>,
    Params(item_param): Params<ItemParam>,
) -> laravel::Result<Json<ItemHours>> {
    let (branch, item) = (branch_param.branch, item_param.item);
    let (base_from, base_to) = base_hours(item).await?;
    let before = current(branch, item).await?;
    if before.0.is_some() || before.1.is_some() {
        // Chỉ request đổi được NULL mới ghi audit, tránh trùng khi 2 request chạy đồng thời (như E-14).
        let affected = db::query!(
            "UPDATE branch_item_overrides SET time_from = NULL, time_to = NULL, updated_at = CURRENT_TIMESTAMP \
             WHERE branch_id = {branch} AND item_id = {item} AND (time_from IS NOT NULL OR time_to IS NOT NULL)"
        )
        .update()
        .await?;
        if affected >= 1 {
            log(user.id, branch, item, &before, &(None, None)).await?;
        }
    }
    Ok(Json(ItemHours {
        branch_id: branch,
        item_id: item,
        time_from: None,
        time_to: None,
        base_time_from: base_from,
        base_time_to: base_to,
    }))
}

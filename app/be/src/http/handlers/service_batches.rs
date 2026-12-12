//! S-01: nhân viên xem lượt gọi chờ xác nhận và xác nhận (món `pending` → `cooking`, ghi `confirmed_by`).
//! Quyền vai trò + chi nhánh đã kiểm bởi middleware ở `routes/web.rs`.
use laravel::auth::Authenticated;
use laravel::db;
use laravel::prelude::*;
use serde::{Deserialize, Serialize};

use crate::http::error::ApiError;
use crate::http::middleware::branches::BranchParam;
use crate::models::User;

#[derive(Serialize)]
pub struct PendingItem {
    id: i64,
    name: String,
    qty: i64,
    note: Option<String>,
    options: Option<serde_json::Value>,
}

#[derive(Serialize)]
pub struct PendingBatch {
    id: i64,
    session_id: i64,
    table_name: String,
    source: String,
    note: Option<String>,
    items: Vec<PendingItem>,
}

#[derive(Deserialize)]
pub struct BatchParam {
    id: i64,
}

/// GET /branches/{branch}/order-batches/pending — lượt chờ xác nhận của phiên đang mở, cũ nhất trước.
pub async fn pending(Params(BranchParam { branch }): Params<BranchParam>) -> laravel::Result<Json<Vec<PendingBatch>>> {
    let batches = db::query!(
        "SELECT b.id, b.session_id, b.source, b.note, t.name AS table_name \
         FROM order_batches b \
         JOIN table_sessions s ON s.id = b.session_id \
         JOIN tables t ON t.id = s.table_id \
         WHERE s.branch_id = {branch} AND s.status = 'open' AND b.status = 'pending' \
         ORDER BY b.created_at, b.id"
    )
    .select()
    .await?;

    let mut out = Vec::with_capacity(batches.len());
    for row in batches {
        let id: i64 = row.try_get("id")?;
        let rows = db::query!(
            "SELECT id, item_name_snapshot, qty, note, options_snapshot FROM order_items \
             WHERE batch_id = {id} AND status = 'pending' ORDER BY id"
        )
        .select()
        .await?;
        let items = rows
            .iter()
            .map(|r| {
                Ok(PendingItem {
                    id: r.try_get("id")?,
                    name: r.try_get("item_name_snapshot")?,
                    qty: r.try_get("qty")?,
                    note: r.try_get("note")?,
                    options: r.try_get("options_snapshot")?,
                })
            })
            .collect::<laravel::Result<Vec<_>>>()?;
        out.push(PendingBatch {
            id,
            session_id: row.try_get("session_id")?,
            table_name: row.try_get("table_name")?,
            source: row.try_get("source")?,
            note: row.try_get("note")?,
            items,
        });
    }
    Ok(Json(out))
}

#[derive(Serialize)]
pub struct Confirmed {
    id: i64,
    status: &'static str,
    confirmed_by: i64,
    items_cooking: u64,
}

/// POST /branches/{branch}/order-batches/{id}/confirm
pub async fn confirm(
    Authenticated(user): Authenticated<User>,
    Params(BranchParam { branch }): Params<BranchParam>,
    Params(BatchParam { id }): Params<BatchParam>,
) -> laravel::Result<Json<Confirmed>> {
    let items_cooking = db::transaction(async |_tx| {
        // Khóa dòng để hai nhân viên bấm cùng lúc chỉ một người thắng.
        let row = db::query!(
            "SELECT b.status, s.status AS session_status FROM order_batches b \
             JOIN table_sessions s ON s.id = b.session_id \
             WHERE b.id = {id} AND s.branch_id = {branch} FOR UPDATE"
        )
        .select_one()
        .await?;
        let Some(row) = row else {
            return laravel::Result::Err(ApiError::not_found("Không tìm thấy lượt gọi."));
        };
        let status: String = row.try_get("status")?;
        let session_status: String = row.try_get("session_status")?;
        if status != "pending" {
            return Err(ApiError::abort(409, "batch_not_pending", "Lượt gọi đã được xác nhận."));
        }
        if session_status != "open" {
            return Err(ApiError::abort(409, "session_closed", "Phiên bàn đã đóng."));
        }
        db::query!(
            "UPDATE order_batches SET status = 'confirmed', confirmed_by = {user.id}, confirmed_at = NOW(), \
             updated_at = NOW() WHERE id = {id}"
        )
        .update()
        .await?;
        let n = db::query!(
            "UPDATE order_items SET status = 'cooking', confirmed_at = NOW(), cooking_at = NOW(), updated_at = NOW() \
             WHERE batch_id = {id} AND status = 'pending'"
        )
        .update()
        .await?;
        laravel::Result::Ok(n)
    })
    .await?;

    Ok(Json(Confirmed {
        id,
        status: "confirmed",
        confirmed_by: user.id,
        items_cooking,
    }))
}

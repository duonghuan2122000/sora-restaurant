//! Đơn của bàn (H-06): khách xem mọi lượt gọi trong phiên của mình, xem `.specify/specs/H-06/spec.md`.
//! Phiên chỉ xác định qua token phiên; mọi truy vấn lọc theo `session_id` lấy từ token.
use laravel::db;
use laravel::prelude::*;
use laravel::time::Timestamp;
use serde::Serialize;

use crate::http::error::ApiError;

#[derive(Serialize)]
pub struct ItemView {
    id: i64,
    name: String,
    unit_price: i64,
    qty: i32,
    options: Option<serde_json::Value>,
    note: Option<String>,
    line_total: i64,
    status: String,
    cancel_reason: Option<String>,
    confirmed_at: Option<Timestamp>,
    cooking_at: Option<Timestamp>,
    ready_at: Option<Timestamp>,
    served_at: Option<Timestamp>,
    cancelled_at: Option<Timestamp>,
}

#[derive(Serialize)]
pub struct BatchView {
    id: i64,
    source: String,
    status: String,
    note: Option<String>,
    created_at: Timestamp,
    items: Vec<ItemView>,
}

#[derive(Serialize)]
pub struct SessionView {
    status: String,
}

#[derive(Serialize)]
pub struct OrdersResponse {
    session: SessionView,
    batches: Vec<BatchView>,
    /// Tổng tham khảo, không tính món đã hủy.
    total: i64,
}

/// GET /customer/sessions/{token}/orders
pub async fn list(Params(token): Params<String>) -> laravel::Result<Json<OrdersResponse>> {
    let session = db::query!("SELECT id, status FROM table_sessions WHERE token = {token}")
        .select_one()
        .await?;
    let Some(session) = session else {
        return Err(ApiError::abort(
            404,
            "invalid_session_token",
            "Phiên không hợp lệ, vui lòng quét lại mã QR.",
        ));
    };
    let session_id: i64 = session.try_get("id")?;
    let session_status: String = session.try_get("status")?;

    let mut batches = Vec::new();
    for row in db::query!(
        "SELECT id, source, status, note, created_at FROM order_batches WHERE session_id = {session_id} ORDER BY id"
    )
    .select()
    .await?
    {
        batches.push(BatchView {
            id: row.try_get("id")?,
            source: row.try_get("source")?,
            status: row.try_get("status")?,
            note: row.try_get("note")?,
            created_at: row.try_get("created_at")?,
            items: Vec::new(),
        });
    }

    let mut total = 0;
    let rows = db::query!(
        "SELECT i.id, i.batch_id, i.item_name_snapshot, i.unit_price_snapshot, i.qty, i.options_snapshot, i.note, \
         i.line_total, i.status, i.cancel_reason, i.confirmed_at, i.cooking_at, i.ready_at, i.served_at, \
         i.cancelled_at FROM order_items i JOIN order_batches b ON b.id = i.batch_id \
         WHERE b.session_id = {session_id} ORDER BY i.id"
    )
    .select()
    .await?;
    for row in rows {
        let batch_id: i64 = row.try_get("batch_id")?;
        let status: String = row.try_get("status")?;
        let line_total: i64 = row.try_get("line_total")?;
        if status != "cancelled" {
            total += line_total;
        }
        let item = ItemView {
            id: row.try_get("id")?,
            name: row.try_get("item_name_snapshot")?,
            unit_price: row.try_get("unit_price_snapshot")?,
            qty: row.try_get("qty")?,
            options: row.try_get("options_snapshot")?,
            note: row.try_get("note")?,
            line_total,
            status,
            cancel_reason: row.try_get("cancel_reason")?,
            confirmed_at: row.try_get("confirmed_at")?,
            cooking_at: row.try_get("cooking_at")?,
            ready_at: row.try_get("ready_at")?,
            served_at: row.try_get("served_at")?,
            cancelled_at: row.try_get("cancelled_at")?,
        };
        if let Some(batch) = batches.iter_mut().find(|b| b.id == batch_id) {
            batch.items.push(item);
        }
    }

    Ok(Json(OrdersResponse {
        session: SessionView { status: session_status },
        batches,
        total,
    }))
}

//! S-01: nhân viên xem lượt gọi chờ xác nhận và xác nhận (món `pending` → `cooking`, ghi `confirmed_by`).
//! Quyền vai trò + chi nhánh đã kiểm bởi middleware ở `routes/web.rs`.
use laravel::auth::Authenticated;
use laravel::db;
use laravel::prelude::*;
use laravel::validation::InvalidInput;
use serde::{Deserialize, Serialize};
use serde_json::json;

use crate::audit::{self, AuditEntry};
use crate::events::{OrderItemStatusChanged, notify_kitchen_batch_confirmed, notify_kitchen_item_cancelled};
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
    let (items_cooking, session_token, item_ids) = db::transaction(async |_tx| {
        // Khóa dòng để hai nhân viên bấm cùng lúc chỉ một người thắng.
        let row = db::query!(
            "SELECT b.status, s.status AS session_status, s.token AS session_token FROM order_batches b \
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
        let rows = db::query!(
            "SELECT id FROM order_items WHERE batch_id = {id} AND status = 'pending' ORDER BY id FOR UPDATE"
        )
        .select()
        .await?;
        let item_ids = rows
            .iter()
            .map(|r| r.try_get("id"))
            .collect::<laravel::Result<Vec<i64>>>()?;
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
        laravel::Result::Ok((n, row.try_get::<String>("session_token")?, item_ids))
    })
    .await?;
    for item_id in item_ids {
        OrderItemStatusChanged::new(session_token.clone(), item_id, id, "cooking", None)
            .dispatch()
            .await?;
    }

    // RT-05: sau khi transaction đã commit mới phát sự kiện cho KDS chi nhánh.
    notify_kitchen_batch_confirmed(branch, id).await;

    Ok(Json(Confirmed {
        id,
        status: "confirmed",
        confirmed_by: user.id,
        items_cooking,
    }))
}

#[derive(Serialize)]
pub struct EditedItem {
    id: i64,
    qty: i64,
    note: Option<String>,
    line_total: i64,
}

#[derive(Serialize)]
pub struct EditedBatch {
    id: i64,
    note: Option<String>,
    items: Vec<EditedItem>,
}

/// Ghi chú rỗng/toàn khoảng trắng → NULL.
fn clean_note(v: &serde_json::Value) -> Option<String> {
    v.as_str().map(str::trim).filter(|s| !s.is_empty()).map(String::from)
}

/// PATCH /branches/{branch}/order-batches/{id} — sửa lượt chờ xác nhận (S-03).
/// Body: `{"note"?: string|null, "items"?: [{"id": N, "qty"?: N, "note"?: string|null}]}`; `qty` chỉ được giảm (0 = bỏ món),
/// không thể bỏ hết món. 404 | 409 `batch_not_pending` | `session_closed` | 422 `items.*`/`note`.
pub async fn update(
    Params(BranchParam { branch }): Params<BranchParam>,
    Params(BatchParam { id }): Params<BatchParam>,
    Json(body): Json<serde_json::Value>,
) -> laravel::Result<Json<EditedBatch>> {
    let invalid = |f: &str, m: &str| laravel::Error::new(422, InvalidInput::new().with(f, m));
    let edits = match body.get("items") {
        None | Some(serde_json::Value::Null) => &Vec::new(),
        Some(v) => v
            .as_array()
            .ok_or_else(|| invalid("items", "Danh sách món không hợp lệ."))?,
    };
    if let Some(n) = body.get("note")
        && !n.is_null()
        && n.as_str().is_none_or(|s| s.chars().count() > 500)
    {
        return Err(invalid("note", "Ghi chú tối đa 500 ký tự."));
    }

    let out = db::transaction(async |_tx| {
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
        if row.try_get::<String>("status")? != "pending" {
            return Err(ApiError::abort(409, "batch_not_pending", "Lượt gọi đã được xác nhận."));
        }
        if row.try_get::<String>("session_status")? != "open" {
            return Err(ApiError::abort(409, "session_closed", "Phiên bàn đã đóng."));
        }
        if let Some(n) = body.get("note") {
            let note = clean_note(n);
            db::query!("UPDATE order_batches SET note = {note}, updated_at = NOW() WHERE id = {id}")
                .update()
                .await?;
        }
        for (i, e) in edits.iter().enumerate() {
            let f = format!("items.{i}");
            let item_id = e
                .get("id")
                .and_then(|v| v.as_i64())
                .ok_or_else(|| invalid(&f, "Thiếu mã món."))?;
            let Some(cur) = db::query!(
                "SELECT qty, unit_price_snapshot FROM order_items WHERE id = {item_id} AND batch_id = {id} AND status = 'pending'"
            )
            .select_one()
            .await?
            else {
                return Err(invalid(&f, "Món không thuộc lượt gọi này."));
            };
            let (old, price): (i64, i64) = (cur.try_get("qty")?, cur.try_get("unit_price_snapshot")?);
            if let Some(q) = e.get("qty") {
                let q = q.as_i64().filter(|q| (0..=old).contains(q));
                let Some(q) = q else {
                    return Err(invalid(&f, "Số lượng chỉ được giảm (0 để bỏ món)."));
                };
                if q == 0 {
                    db::query!("DELETE FROM order_items WHERE id = {item_id}").delete().await?;
                    continue;
                }
                let total = q * price;
                db::query!("UPDATE order_items SET qty = {q}, line_total = {total}, updated_at = NOW() WHERE id = {item_id}")
                    .update()
                    .await?;
            }
            if let Some(n) = e.get("note") {
                let note = clean_note(n);
                db::query!("UPDATE order_items SET note = {note}, updated_at = NOW() WHERE id = {item_id}")
                    .update()
                    .await?;
            }
        }
        let rows = db::query!("SELECT id, qty, note, line_total FROM order_items WHERE batch_id = {id} ORDER BY id")
            .select()
            .await?;
        if rows.is_empty() {
            return Err(invalid("items", "Không thể bỏ hết món; hãy hủy món."));
        }
        let items = rows
            .iter()
            .map(|r| {
                Ok(EditedItem {
                    id: r.try_get("id")?,
                    qty: r.try_get("qty")?,
                    note: r.try_get("note")?,
                    line_total: r.try_get("line_total")?,
                })
            })
            .collect::<laravel::Result<Vec<_>>>()?;
        let note = db::query!("SELECT note FROM order_batches WHERE id = {id}")
            .scalar::<String>()
            .await?;
        laravel::Result::Ok(EditedBatch { id, note, items })
    })
    .await?;
    Ok(Json(out))
}

#[derive(Deserialize)]
pub struct ItemParam {
    id: i64,
}

#[derive(Serialize)]
pub struct Cancelled {
    id: i64,
    status: &'static str,
    cancel_reason: Option<String>,
    cancelled_by: i64,
}

/// POST /branches/{branch}/order-items/{id}/cancel — S-05 hủy món.
/// Body tùy chọn `{"reason"?: string}`. Món `pending`: Owner/Manager/Staff, lý do tùy chọn.
/// Món `cooking`: chỉ Owner/Manager, bắt buộc lý do (BR-09, tối đa 500 ký tự). Ghi nhật ký `order_item.cancel`.
/// 404 | 403 | 409 `session_closed` | `item_not_cancellable` | 422 `reason`.
pub async fn cancel(
    Authenticated(user): Authenticated<User>,
    Params(BranchParam { branch }): Params<BranchParam>,
    Params(ItemParam { id }): Params<ItemParam>,
    Json(body): Json<serde_json::Value>,
) -> laravel::Result<Json<Cancelled>> {
    let invalid = |f: &str, m: &str| laravel::Error::new(422, InvalidInput::new().with(f, m));
    let reason = match body.get("reason") {
        None | Some(serde_json::Value::Null) => None,
        Some(serde_json::Value::String(s)) => Some(s.trim().to_string()).filter(|s| !s.is_empty()),
        Some(_) => return Err(invalid("reason", "Lý do không hợp lệ.")),
    };
    if reason.as_ref().is_some_and(|s| s.chars().count() > 500) {
        return Err(invalid("reason", "Lý do tối đa 500 ký tự."));
    }

    let out = db::transaction(async |_tx| {
        // Khóa dòng món để hai người hủy cùng lúc chỉ một người thắng.
        let row = db::query!(
            "SELECT i.status, i.qty, i.line_total, i.batch_id, s.status AS session_status, s.token AS session_token \
             FROM order_items i JOIN order_batches b ON b.id = i.batch_id \
             JOIN table_sessions s ON s.id = b.session_id \
             WHERE i.id = {id} AND s.branch_id = {branch} FOR UPDATE"
        )
        .select_one()
        .await?;
        let Some(row) = row else {
            return laravel::Result::Err(ApiError::not_found("Không tìm thấy món."));
        };
        let status: String = row.try_get("status")?;
        if status != "pending" && status != "cooking" {
            return Err(ApiError::abort(
                409,
                "item_not_cancellable",
                "Món không ở trạng thái có thể hủy.",
            ));
        }
        if status == "cooking" {
            if !matches!(user.role.as_str(), "owner" | "manager") {
                return Err(ApiError::forbidden("Chỉ Manager/Owner được hủy món đang làm."));
            }
            if reason.is_none() {
                return Err(invalid("reason", "Hủy món đang làm phải nhập lý do."));
            }
        }
        if row.try_get::<String>("session_status")? != "open" {
            return Err(ApiError::abort(409, "session_closed", "Phiên bàn đã đóng."));
        }
        db::query!(
            "UPDATE order_items SET status = 'cancelled', cancel_reason = {reason}, cancelled_by = {user.id}, \
             cancelled_at = NOW(), updated_at = NOW() WHERE id = {id}"
        )
        .update()
        .await?;
        audit::record(
            AuditEntry::new("order_item.cancel", "order_item")
                .user(user.id)
                .branch(branch)
                .entity_id(id)
                .before(json!({
                    "status": status,
                    "qty": row.try_get::<i64>("qty")?,
                    "line_total": row.try_get::<i64>("line_total")?,
                    "batch_id": row.try_get::<i64>("batch_id")?,
                }))
                .after(json!({"status": "cancelled", "cancel_reason": reason})),
        )
        .await?;
        laravel::Result::Ok((
            Cancelled {
                id,
                status: "cancelled",
                cancel_reason: reason,
                cancelled_by: user.id,
            },
            row.try_get::<i64>("batch_id")?,
            row.try_get::<String>("session_token")?,
        ))
    })
    .await?;
    let (cancelled, batch_id, session_token) = out;
    // RT-05: món đã hủy xong mới phát sự kiện cho KDS chi nhánh.
    notify_kitchen_item_cancelled(branch, batch_id, id).await;
    OrderItemStatusChanged::new(
        session_token,
        id,
        batch_id,
        "cancelled",
        cancelled.cancel_reason.clone(),
    )
    .dispatch()
    .await?;
    Ok(Json(cancelled))
}

#[derive(Serialize)]
pub struct ReadyItem {
    id: i64,
    session_id: i64,
    table_name: String,
    name: String,
    qty: i64,
    note: Option<String>,
    ready_at: Option<String>,
}

/// GET /branches/{branch}/order-items/ready — S-10: món Sẵn sàng của các phiên đang mở thuộc chi nhánh, cũ trước.
pub async fn ready_items(Params(BranchParam { branch }): Params<BranchParam>) -> laravel::Result<Json<Vec<ReadyItem>>> {
    let rows = db::query!(
        "SELECT i.id, b.session_id, t.name AS table_name, i.item_name_snapshot, i.qty, i.note, \
         CAST(i.ready_at AS CHAR) AS ready_at \
         FROM order_items i \
         JOIN order_batches b ON b.id = i.batch_id \
         JOIN table_sessions s ON s.id = b.session_id \
         JOIN tables t ON t.id = s.table_id \
         WHERE s.branch_id = {branch} AND s.status = 'open' AND i.status = 'ready' \
         ORDER BY i.ready_at, i.id"
    )
    .select()
    .await?;

    let items = rows
        .iter()
        .map(|r| {
            Ok(ReadyItem {
                id: r.try_get("id")?,
                session_id: r.try_get("session_id")?,
                table_name: r.try_get("table_name")?,
                name: r.try_get("item_name_snapshot")?,
                qty: r.try_get("qty")?,
                note: r.try_get("note")?,
                ready_at: r.try_get("ready_at")?,
            })
        })
        .collect::<laravel::Result<Vec<_>>>()?;
    Ok(Json(items))
}

#[derive(Serialize)]
pub struct Served {
    id: i64,
    status: &'static str,
    served_at: String,
}

/// POST /branches/{branch}/order-items/{id}/serve — S-10: đánh dấu món Sẵn sàng → Đã phục vụ.
/// 404 | 409 `item_not_ready` | `session_closed`.
pub async fn serve(
    Params(BranchParam { branch }): Params<BranchParam>,
    Params(ItemParam { id }): Params<ItemParam>,
) -> laravel::Result<Json<Served>> {
    let (served_at, batch_id, session_token) = db::transaction(async |_tx| {
        // Khóa dòng món để hai nhân viên bưng cùng lúc chỉ một người thắng.
        let row = db::query!(
            "SELECT i.status, i.batch_id, s.status AS session_status, s.token AS session_token \
             FROM order_items i JOIN order_batches b ON b.id = i.batch_id \
             JOIN table_sessions s ON s.id = b.session_id \
             WHERE i.id = {id} AND s.branch_id = {branch} FOR UPDATE"
        )
        .select_one()
        .await?;
        let Some(row) = row else {
            return laravel::Result::Err(ApiError::not_found("Không tìm thấy món."));
        };
        if row.try_get::<String>("status")? != "ready" {
            return Err(ApiError::abort(
                409,
                "item_not_ready",
                "Món không ở trạng thái Sẵn sàng.",
            ));
        }
        if row.try_get::<String>("session_status")? != "open" {
            return Err(ApiError::abort(409, "session_closed", "Phiên bàn đã đóng."));
        }
        db::query!("UPDATE order_items SET status = 'served', served_at = NOW(), updated_at = NOW() WHERE id = {id}")
            .update()
            .await?;
        let served_at = db::query!("SELECT CAST(served_at AS CHAR) AS served_at FROM order_items WHERE id = {id}")
            .scalar::<String>()
            .await?;
        laravel::Result::Ok((
            served_at,
            row.try_get::<i64>("batch_id")?,
            row.try_get::<String>("session_token")?,
        ))
    })
    .await?;
    OrderItemStatusChanged::new(session_token, id, batch_id, "served", None)
        .dispatch()
        .await?;
    Ok(Json(Served {
        id,
        status: "served",
        served_at: served_at.unwrap_or_default(),
    }))
}

//! Đơn của bàn (H-06): khách xem mọi lượt gọi trong phiên của mình, xem `.specify/specs/H-06/spec.md`.
//! H-08: khách tự hủy món còn Chờ xác nhận (lượt gọi và món đều `pending`).
//! Phiên chỉ xác định qua token phiên; mọi truy vấn lọc theo `session_id` lấy từ token.
//! S-15: nhân viên thêm món hộ khách vào phiên đang mở (`source = staff`), dùng chung định giá + tạo lượt.
use laravel::db;
use laravel::prelude::*;
use laravel::rate_limit::{self, Limit};
use laravel::time::Timestamp;
use laravel::validation::{InvalidInput, ValidRequest};
use serde::{Deserialize, Serialize};
use serde_json::json;

use crate::audit::{self, AuditEntry};
use crate::events::{
    OrderBatchCreated, OrderItemStatusChanged, notify_kitchen_batch_confirmed, notify_kitchen_item_cancelled,
};
use crate::http::error::ApiError;
use crate::http::middleware::branches::BranchParam;
use crate::services::cart::{CartLine, LineError, price_cart};

/// BR-17: tối đa 50 dòng mỗi lượt gọi (số phần mỗi dòng 1..=99 do `price_cart` kiểm).
const MAX_LINES: usize = 50;
/// Lý do ghi khi khách tự hủy (khách không đăng nhập nên `cancelled_by` để NULL).
const GUEST_CANCEL_REASON: &str = "Khách tự hủy";
const VN_OFFSET_SECS: i64 = 7 * 3600;

#[laravel::input]
#[validate(anyone)]
pub struct LineInput {
    item_id: i64,
    qty: i64,
    option_ids: Option<Vec<i64>>,
    seen_price: Option<i64>,
    #[validate(max_length(500))]
    note: Option<String>,
}

#[laravel::input]
#[validate(anyone)]
pub struct CreateOrder {
    #[validate(required, min_length(8), max_length(64))]
    idempotency_key: String,
    #[validate(max_length(500))]
    note: Option<String>,
    lines: Vec<LineInput>,
}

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
    /// Bàn hiện tại của phiên (RT-07: trang khách đồng bộ lại sau khi mất kết nối).
    table_id: i64,
    table_name: String,
    /// Các bàn đã gộp vào phiên (khách ngồi ở đó không bị coi là "đã chuyển bàn").
    merged_table_ids: Vec<i64>,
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
    let session = db::query!(
        "SELECT s.id, s.status, s.table_id, t.name AS table_name FROM table_sessions s \
         JOIN tables t ON t.id = s.table_id WHERE s.token = {token}"
    )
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
    let merged_table_ids = db::query!("SELECT table_id FROM session_tables WHERE session_id = {session_id}")
        .select()
        .await?
        .iter()
        .map(|r| r.try_get("table_id"))
        .collect::<Result<Vec<i64>, _>>()?;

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
        session: SessionView {
            status: session_status,
            table_id: session.try_get("table_id")?,
            table_name: session.try_get("table_name")?,
            merged_table_ids,
        },
        batches,
        total,
    }))
}

#[derive(Deserialize)]
pub struct SessionTokenParam {
    token: String,
}

#[derive(Deserialize)]
pub struct ItemIdParam {
    id: i64,
}

#[derive(Deserialize)]
pub struct StaffSessionParam {
    id: i64,
}

#[derive(Serialize)]
pub struct CancelledItem {
    id: i64,
    status: &'static str,
    cancel_reason: &'static str,
}

/// POST /customer/sessions/{token}/items/{id}/cancel — khách tự hủy món Chờ xác nhận (H-08).
/// Chỉ hủy được khi phiên `open`, lượt gọi `pending` và món `pending`; từ Đang làm trở đi → 409.
pub async fn cancel_item(
    Params(SessionTokenParam { token }): Params<SessionTokenParam>,
    Params(ItemIdParam { id }): Params<ItemIdParam>,
) -> laravel::Result<Json<CancelledItem>> {
    let session = db::query!("SELECT id, branch_id, status FROM table_sessions WHERE token = {token}")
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
    let branch_id: i64 = session.try_get("branch_id")?;
    if session.try_get::<String>("status")? != "open" {
        return Err(ApiError::abort(
            409,
            "session_closed",
            "Phiên đã đóng, không hủy được món.",
        ));
    }

    let reason = GUEST_CANCEL_REASON;
    let batch_id = db::transaction(async |_tx| {
        // Khóa dòng để hủy và xác nhận lượt gọi chạy đồng thời chỉ một bên thắng.
        let row = db::query!(
            "SELECT i.status AS item_status, i.batch_id, b.status AS batch_status FROM order_items i \
             JOIN order_batches b ON b.id = i.batch_id \
             WHERE i.id = {id} AND b.session_id = {session_id} FOR UPDATE"
        )
        .select_one()
        .await?;
        let Some(row) = row else {
            return laravel::Result::Err(ApiError::abort(
                404,
                "item_not_found",
                "Không tìm thấy món trong phiên này.",
            ));
        };
        let item_status: String = row.try_get("item_status")?;
        let batch_status: String = row.try_get("batch_status")?;
        if item_status != "pending" || batch_status != "pending" {
            return Err(ApiError::abort(
                409,
                "item_not_cancellable",
                "Món đã được xác nhận, không tự hủy được; vui lòng gọi nhân viên.",
            ));
        }
        db::query!(
            "UPDATE order_items SET status = 'cancelled', cancel_reason = {reason}, cancelled_at = NOW(), \
             updated_at = NOW() WHERE id = {id}"
        )
        .update()
        .await?;
        audit::record(
            AuditEntry::new("order_item.cancel", "order_item")
                .branch(branch_id)
                .entity_id(id)
                .before(json!({"status": "pending"}))
                .after(json!({"status": "cancelled", "reason": reason, "by": "guest"})),
        )
        .await?;
        row.try_get::<i64>("batch_id")
    })
    .await?;
    // RT-05: phát sự kiện hủy món cho KDS chi nhánh sau khi đã commit.
    notify_kitchen_item_cancelled(branch_id, batch_id, id).await;
    OrderItemStatusChanged::new(token, id, batch_id, "cancelled", Some(GUEST_CANCEL_REASON.to_string()))
        .dispatch()
        .await?;

    Ok(Json(CancelledItem {
        id,
        status: "cancelled",
        cancel_reason: GUEST_CANCEL_REASON,
    }))
}

/// Mã lỗi dòng cho client: `sold_out`, `price_changed:<cũ>:<mới>`, `outside_window:<từ>:<đến>`...
fn line_error(e: &LineError) -> String {
    match e {
        LineError::Unavailable => "unavailable".into(),
        LineError::SoldOut => "sold_out".into(),
        LineError::PriceChanged { old, new } => format!("price_changed:{old}:{new}"),
        LineError::OutsideWindow { from, to } => format!("outside_window:{from}:{to}"),
        LineError::InvalidOption => "invalid_option".into(),
        LineError::InvalidQty => "invalid_qty".into(),
    }
}

/// Lượt gọi đã có theo khóa idempotency: `(batch_id, session_id)`.
async fn find_by_key(key: &str) -> laravel::Result<Option<(i64, i64)>> {
    let row = db::query!("SELECT id, session_id FROM order_batches WHERE idempotency_key = {key}")
        .select_one()
        .await?;
    match row {
        Some(r) => Ok(Some((r.try_get("id")?, r.try_get("session_id")?))),
        None => Ok(None),
    }
}

#[derive(Serialize)]
pub struct CreatedOrder {
    id: i64,
    status: String,
    /// `true` nếu khóa idempotency đã dùng trước đó và đây là lượt cũ.
    replayed: bool,
}

async fn replay(batch_id: i64) -> laravel::Result<(StatusCode, Json<CreatedOrder>)> {
    let status: String = db::query!("SELECT status FROM order_batches WHERE id = {batch_id}")
        .scalar::<String>()
        .await?
        .unwrap_or_default();
    Ok((
        StatusCode::OK,
        Json(CreatedOrder {
            id: batch_id,
            status,
            replayed: true,
        }),
    ))
}

/// Định giá giỏ rồi tạo lượt gọi + món trong transaction (dùng chung khách H-03 và nhân viên S-15).
/// `None` = chỉ insert lượt lỗi do trùng khóa idempotency (gửi đồng thời); bên gọi tra lại bằng `find_by_key`.
async fn create_batch(
    session_id: i64,
    branch_id: i64,
    source: &str,
    auto_confirm: bool,
    form: &CreateOrder,
) -> laravel::Result<Option<(i64, String)>> {
    if form.lines.is_empty() || form.lines.len() > MAX_LINES {
        return Err(ApiError::abort(
            422,
            "invalid_line_count",
            "Mỗi lượt gọi cần từ 1 đến 50 dòng món.",
        ));
    }

    let lines: Vec<CartLine> = form
        .lines
        .iter()
        .map(|l| CartLine {
            item_id: l.item_id,
            qty: l.qty,
            option_ids: l.option_ids.clone().unwrap_or_default(),
            seen_price: l.seen_price,
        })
        .collect();
    let now_min = (laravel::now().timestamp().as_second() + VN_OFFSET_SECS).rem_euclid(86_400) / 60;
    let quote = price_cart(branch_id, &lines, now_min).await?;
    if !quote.is_ok() {
        let mut input = InvalidInput::new();
        for (i, l) in quote.lines.iter().enumerate() {
            if let Err(e) = l {
                input = input.with(format!("line_{i}"), line_error(e));
            }
        }
        return Err(laravel::Error::new(422, input));
    }

    let batch_status = if auto_confirm { "confirmed" } else { "pending" };
    let key = form.idempotency_key.clone();
    let note = form.note.clone();
    let created = db::transaction(async |_tx| {
        let inserted = if auto_confirm {
            db::query!(
                "INSERT INTO order_batches (session_id, idempotency_key, source, status, note, confirmed_at, created_at, updated_at) \
                 VALUES ({session_id}, {key}, {source}, {batch_status}, {note}, NOW(), NOW(), NOW())"
            )
            .insert()
            .await
        } else {
            db::query!(
                "INSERT INTO order_batches (session_id, idempotency_key, source, status, note, created_at, updated_at) \
                 VALUES ({session_id}, {key}, {source}, {batch_status}, {note}, NOW(), NOW())"
            )
            .insert()
            .await
        };
        if inserted.is_err() {
            return laravel::Result::Ok(None); // trùng khóa do gửi đồng thời; tra lại bên ngoài
        }
        let batch_id: i64 = db::query!("SELECT id FROM order_batches WHERE idempotency_key = {key}")
            .scalar::<i64>()
            .await?
            .expect("vừa insert xong");
        for (priced, input) in quote.lines.iter().zip(&form.lines) {
            let p = priced.as_ref().expect("đã kiểm is_ok");
            let options: Vec<_> = p
                .options
                .iter()
                .map(|(id, name, delta)| json!({"id": id, "name": name, "price_delta": delta}))
                .collect();
            let options = if options.is_empty() {
                None
            } else {
                Some(serde_json::Value::from(options))
            };
            let line_note = input.note.clone();
            db::query!(
                "INSERT INTO order_items (batch_id, item_id, item_name_snapshot, unit_price_snapshot, qty, options_snapshot, \
                 note, line_total, status, confirmed_at, cooking_at, created_at, updated_at) \
                 VALUES ({batch_id}, {p.item_id}, {p.name}, {p.unit_price}, {p.qty}, {options}, {line_note}, {p.line_total}, \
                 IF({auto_confirm}, 'cooking', 'pending'), IF({auto_confirm}, NOW(), NULL), IF({auto_confirm}, NOW(), NULL), \
                 NOW(), NOW())"
            )
            .insert()
            .await?;
        }
        laravel::Result::Ok(Some(batch_id))
    })
    .await?;

    Ok(created.map(|id| (id, batch_status.to_owned())))
}

/// RT-04: phát sự kiện lượt gọi mới chờ xác nhận tới màn nhân viên của chi nhánh (`branch.{id}.service`).
async fn broadcast_new_batch(batch_id: i64, session_id: i64, branch_id: i64) -> laravel::Result<()> {
    let row = db::query!(
        "SELECT b.source, t.name AS table_name FROM order_batches b \
         JOIN table_sessions s ON s.id = b.session_id JOIN tables t ON t.id = s.table_id \
         WHERE b.id = {batch_id}"
    )
    .select_one()
    .await?;
    let Some(row) = row else {
        return Ok(());
    };
    OrderBatchCreated {
        batch_id,
        session_id,
        table_name: row.try_get("table_name")?,
        source: row.try_get("source")?,
        branch_id,
    }
    .dispatch()
    .await
}

/// Trả kết quả tạo lượt gọi; nếu insert lượt trùng khóa do gửi đồng thời thì tra lại và trả bản ghi đã có.
/// RT-05: lượt mới tạo ở trạng thái `confirmed` (Tự động xác nhận) phát sự kiện cho KDS chi nhánh; replay không phát lại.
async fn finish_create(
    session_id: i64,
    branch_id: i64,
    key: &str,
    created: Option<(i64, String)>,
) -> laravel::Result<(StatusCode, Json<CreatedOrder>)> {
    match created {
        Some((id, status)) => {
            // Chỉ lượt chờ xác nhận mới báo màn nhân viên; lượt tự động xác nhận không nằm ở danh sách chờ.
            if status == "pending"
                && let Err(error) = broadcast_new_batch(id, session_id, branch_id).await
            {
                // Lượt gọi đã tạo xong: lỗi Reverb chỉ ghi nhận, không làm khách gửi đơn thất bại.
                laravel::report(error);
            }
            // RT-05: lượt tự động xác nhận báo KDS chi nhánh; replay không phát lại.
            if status == "confirmed" {
                notify_kitchen_batch_confirmed(branch_id, id).await;
            }
            Ok((
                StatusCode::CREATED,
                Json(CreatedOrder {
                    id,
                    status,
                    replayed: false,
                }),
            ))
        }
        None => match find_by_key(key).await? {
            Some((id, owner)) if owner == session_id => replay(id).await,
            _ => Err(ApiError::conflict("Khóa gửi đã được dùng, hãy thử lại.")),
        },
    }
}

/// POST /customer/sessions/{token}/orders
pub async fn create(
    Params(token): Params<String>,
    form: ValidRequest<CreateOrder>,
) -> laravel::Result<(StatusCode, Json<CreatedOrder>)> {
    let session = db::query!("SELECT id, branch_id, status FROM table_sessions WHERE token = {token}")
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
    let branch_id: i64 = session.try_get("branch_id")?;
    let status: String = session.try_get("status")?;
    if status != "open" {
        return Err(ApiError::abort(
            409,
            "session_closed",
            "Phiên đã đóng, không gửi được món.",
        ));
    }

    let key = form.idempotency_key.clone();
    if let Some((id, owner)) = find_by_key(&key).await? {
        if owner != session_id {
            return Err(ApiError::conflict("Khóa gửi đã được dùng, hãy thử lại."));
        }
        return replay(id).await;
    }

    rate_limit::attempt(&format!("order:{token}"), Limit::per(10, 5.minutes())).await??;

    let branch = db::query!("SELECT status, ordering_enabled, auto_confirm FROM branches WHERE id = {branch_id}")
        .select_one()
        .await?
        .ok_or_else(|| ApiError::not_found("Không tìm thấy chi nhánh."))?;
    let branch_status: String = branch.try_get("status")?;
    let ordering_enabled: bool = branch.try_get("ordering_enabled")?;
    let auto_confirm: bool = branch.try_get("auto_confirm")?;
    if branch_status != "active" || !ordering_enabled {
        return Err(ApiError::abort(
            409,
            "ordering_disabled",
            "Chi nhánh đang tạm ngưng nhận món, vui lòng gọi nhân viên.",
        ));
    }

    let created = create_batch(session_id, branch_id, "guest", auto_confirm, &form).await?;
    finish_create(session_id, branch_id, &key, created).await
}

/// POST /branches/{branch}/sessions/{id}/orders — nhân viên thêm món hộ khách (S-15), `source = staff`.
/// 404 phiên không thuộc chi nhánh | 409 `session_closed` | 422 như `/customer/sessions/{token}/orders`.
pub async fn staff_create(
    Params(BranchParam { branch }): Params<BranchParam>,
    Params(StaffSessionParam { id }): Params<StaffSessionParam>,
    form: ValidRequest<CreateOrder>,
) -> laravel::Result<(StatusCode, Json<CreatedOrder>)> {
    let session =
        db::query!("SELECT id, branch_id, status FROM table_sessions WHERE id = {id} AND branch_id = {branch}")
            .select_one()
            .await?;
    let Some(session) = session else {
        return Err(ApiError::not_found("Không tìm thấy phiên bàn."));
    };
    if session.try_get::<String>("status")? != "open" {
        return Err(ApiError::abort(
            409,
            "session_closed",
            "Phiên đã đóng, không gửi được món.",
        ));
    }
    let branch_id: i64 = session.try_get("branch_id")?;

    let key = form.idempotency_key.clone();
    if let Some((batch_id, owner)) = find_by_key(&key).await? {
        if owner != id {
            return Err(ApiError::conflict("Khóa gửi đã được dùng, hãy thử lại."));
        }
        return replay(batch_id).await;
    }

    // Nhân viên thêm hộ không bị chặn bởi cờ `ordering_enabled` (dành cho khách tự gọi); vẫn áp dụng `auto_confirm`.
    let auto_confirm: bool = db::query!("SELECT auto_confirm FROM branches WHERE id = {branch_id}")
        .scalar::<bool>()
        .await?
        .unwrap_or(false);
    let created = create_batch(id, branch_id, "staff", auto_confirm, &form).await?;
    finish_create(id, branch_id, &key, created).await
}

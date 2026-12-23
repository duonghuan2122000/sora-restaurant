//! G-01: khách gửi yêu cầu tới nhân viên — xem `.specify/specs/G-01/plan.md`.
//! Mỗi loại yêu cầu chỉ có 1 bản đang mở trên một bàn tại một thời điểm, chống spam 30 giây theo loại,
//! và áp rate limit chung theo phiên để chặn lạm dụng diện rộng.
//! G-03: nhân viên xem danh sách yêu cầu đang mở và tiếp nhận / xử lý xong (ghi `handled_by`, `handled_at`).
use laravel::auth::Authenticated;
use laravel::db;
use laravel::prelude::*;
use laravel::rate_limit::{self, Limit};
use laravel::time::Timestamp;
use laravel::validation::ValidRequest;
use serde::{Deserialize, Serialize};

use crate::events::ServiceRequestCreated;
use crate::http::error::ApiError;
use crate::http::middleware::branches::BranchParam;
use crate::models::User;

/// Yêu cầu đang mở (chưa xử lý xong) vẫn chặn trùng/được tính cho chống spam.
const OPEN_STATUSES: [&str; 2] = ["pending", "acknowledged"];

/// Khoảng chống spam: cùng loại, cùng bàn, không được gửi lại trong thời gian này.
const COOLDOWN_SECONDS: i64 = 30;

#[derive(Clone, Copy, Debug, Serialize, Deserialize, Enum)]
#[serde(rename_all = "snake_case")]
pub enum RequestType {
    CallStaff,
    NeedItem,
    Other,
}

impl RequestType {
    fn as_str(self) -> &'static str {
        match self {
            RequestType::CallStaff => "call_staff",
            RequestType::NeedItem => "need_item",
            RequestType::Other => "other",
        }
    }
}

#[laravel::input]
#[validate(anyone)]
pub struct CreateServiceRequest {
    #[validate(required)]
    r#type: RequestType,
    #[validate(max_length(500))]
    note: Option<String>,
}

#[derive(Serialize)]
pub struct ServiceRequestView {
    id: i64,
    r#type: String,
    note: Option<String>,
    status: String,
}

struct Session {
    id: i64,
    branch_id: i64,
    status: String,
}

async fn find_session(token: &str) -> laravel::Result<Session> {
    let row = db::query!("SELECT id, branch_id, status FROM table_sessions WHERE token = {token}")
        .select_one()
        .await?;
    let Some(row) = row else {
        return Err(ApiError::abort(
            404,
            "invalid_session_token",
            "Phiên không hợp lệ, vui lòng quét lại mã QR.",
        ));
    };
    Ok(Session {
        id: row.try_get("id")?,
        branch_id: row.try_get("branch_id")?,
        status: row.try_get("status")?,
    })
}

/// Yêu cầu cùng loại, cùng phiên, còn mở hoặc vừa gửi trong 30 giây — khóa dòng để tránh race khi
/// nhiều người cùng bàn gửi đồng thời (theo pattern `open_session_for_update` ở `customer_sessions.rs`).
async fn blocking_request(session_id: i64, request_type: &str) -> laravel::Result<Option<(String, bool)>> {
    let rows = db::query!(
        "SELECT status, created_at FROM service_requests \
         WHERE session_id = {session_id} AND type = {request_type} \
         ORDER BY created_at DESC LIMIT 1 FOR UPDATE"
    )
    .select()
    .await?;
    let Some(row) = rows.into_iter().next() else {
        return Ok(None);
    };
    let status: String = row.try_get("status")?;
    let created_at: Timestamp = row.try_get("created_at")?;
    let is_open = OPEN_STATUSES.contains(&status.as_str());
    let within_cooldown = created_at.diff_in_seconds(&laravel::now().timestamp()).abs() < COOLDOWN_SECONDS;
    if is_open {
        return Ok(Some((status, true)));
    }
    if within_cooldown {
        return Ok(Some((status, false)));
    }
    Ok(None)
}

fn request_limit() -> Limit {
    // Đủ rộng cho nhu cầu thật (nhiều loại, nhiều lượt trong buổi ăn) nhưng chặn được gửi dồn dập.
    Limit::per(10, 5.minutes())
}

/// POST /customer/sessions/{token}/service-requests
pub async fn create(
    Params(token): Params<String>,
    form: ValidRequest<CreateServiceRequest>,
) -> laravel::Result<(StatusCode, Json<ServiceRequestView>)> {
    let session = find_session(&token).await?;
    if session.status != "open" {
        return Err(ApiError::abort(
            409,
            "session_closed",
            "Phiên đã đóng, không gửi được yêu cầu.",
        ));
    }

    let limit_key = format!("service-request:{token}");
    rate_limit::attempt(&limit_key, request_limit()).await??;

    let request_type = form.r#type.as_str();
    let note = form.note.clone();

    let created = db::transaction(async |_tx| {
        if let Some((_, is_open)) = blocking_request(session.id, request_type).await? {
            let error = if is_open {
                ApiError::abort(
                    409,
                    "duplicate_request",
                    "Đã có yêu cầu cùng loại đang chờ xử lý, vui lòng đợi nhân viên.",
                )
            } else {
                ApiError::abort(
                    429,
                    "request_cooldown",
                    "Vừa gửi yêu cầu này, vui lòng đợi ít giây rồi thử lại.",
                )
            };
            return laravel::Result::Err(error);
        }

        // Dùng giờ của ứng dụng (laravel::now()), không phải NOW() của DB, để test di chuyển thời
        // gian (`app.travel`) ảnh hưởng đúng tới chống spam 30 giây ở `blocking_request`.
        let now = laravel::now().timestamp();
        db::query!(
            "INSERT INTO service_requests (session_id, type, note, status, created_at, updated_at) \
             VALUES ({session.id}, {request_type}, {note}, 'pending', {now}, {now})"
        )
        .insert()
        .await?;

        let id: i64 = db::query!(
            "SELECT id FROM service_requests WHERE session_id = {session.id} AND type = {request_type} \
             ORDER BY id DESC LIMIT 1"
        )
        .scalar::<i64>()
        .await?
        .expect("vừa insert xong");

        laravel::Result::Ok(id)
    })
    .await?;

    // Yêu cầu đã lưu: lỗi Reverb chỉ ghi nhận, không làm khách gửi thất bại.
    let event = ServiceRequestCreated {
        request_id: created,
        branch_id: session.branch_id,
    };
    if let Err(error) = event.dispatch().await {
        laravel::report(error);
    }

    Ok((
        StatusCode::CREATED,
        Json(ServiceRequestView {
            id: created,
            r#type: request_type.to_owned(),
            note,
            status: "pending".to_owned(),
        }),
    ))
}

// ---------------------------------------------------------------------------
// G-03: nhân viên xem và xử lý yêu cầu đang mở của chi nhánh.
// Quyền vai trò + chi nhánh đã kiểm bởi middleware ở `routes/web.rs`.
// ---------------------------------------------------------------------------

#[derive(Serialize)]
pub struct StaffRequestView {
    id: i64,
    session_id: i64,
    table_name: String,
    r#type: String,
    note: Option<String>,
    status: String,
    created_at: String,
    handled_by: Option<i64>,
    handled_by_name: Option<String>,
}

#[derive(Serialize)]
pub struct Handled {
    id: i64,
    status: &'static str,
    handled_by: i64,
    handled_at: Option<String>,
}

#[derive(Deserialize)]
pub struct RequestIdParam {
    id: i64,
}

/// GET /branches/{branch}/service-requests — yêu cầu đang mở của các phiên `open` thuộc chi nhánh, cũ nhất trước.
pub async fn index(
    Params(BranchParam { branch }): Params<BranchParam>,
) -> laravel::Result<Json<Vec<StaffRequestView>>> {
    let rows = db::query!(
        "SELECT r.id, r.session_id, t.name AS table_name, r.type, r.note, r.status, \
         CAST(r.created_at AS CHAR) AS created_at, r.handled_by, u.name AS handled_by_name \
         FROM service_requests r \
         JOIN table_sessions s ON s.id = r.session_id \
         JOIN tables t ON t.id = s.table_id \
         LEFT JOIN users u ON u.id = r.handled_by \
         WHERE s.branch_id = {branch} AND s.status = 'open' AND r.status IN ('pending', 'acknowledged') \
         ORDER BY r.created_at, r.id"
    )
    .select()
    .await?;

    let out = rows
        .iter()
        .map(|r| {
            Ok(StaffRequestView {
                id: r.try_get("id")?,
                session_id: r.try_get("session_id")?,
                table_name: r.try_get("table_name")?,
                r#type: r.try_get("type")?,
                note: r.try_get("note")?,
                status: r.try_get("status")?,
                created_at: r.try_get("created_at")?,
                handled_by: r.try_get("handled_by")?,
                handled_by_name: r.try_get("handled_by_name")?,
            })
        })
        .collect::<laravel::Result<Vec<_>>>()?;
    Ok(Json(out))
}

/// Chuyển trạng thái yêu cầu trong 1 transaction có khóa dòng: 2 nhân viên bấm cùng lúc chỉ 1 người thắng,
/// `handled_by` không bị ghi đè bởi thao tác thua.
async fn transition(
    user_id: i64,
    branch: i64,
    id: i64,
    target: &'static str,
    allowed_from: &[&str],
    conflict_code: &'static str,
    conflict_message: &'static str,
) -> laravel::Result<Json<Handled>> {
    let handled_at = db::transaction(async |_tx| {
        let row = db::query!(
            "SELECT r.status, s.status AS session_status FROM service_requests r \
             JOIN table_sessions s ON s.id = r.session_id \
             WHERE r.id = {id} AND s.branch_id = {branch} FOR UPDATE"
        )
        .select_one()
        .await?;
        let Some(row) = row else {
            return laravel::Result::Err(ApiError::not_found("Không tìm thấy yêu cầu."));
        };
        let session_status: String = row.try_get("session_status")?;
        if session_status != "open" {
            return Err(ApiError::abort(409, "session_closed", "Phiên bàn đã đóng."));
        }
        let status: String = row.try_get("status")?;
        if !allowed_from.contains(&status.as_str()) {
            return Err(ApiError::abort(409, conflict_code, conflict_message));
        }
        db::query!(
            "UPDATE service_requests SET status = {target}, handled_by = {user_id}, handled_at = NOW(), \
             updated_at = NOW() WHERE id = {id}"
        )
        .update()
        .await?;
        let updated = db::query!("SELECT CAST(handled_at AS CHAR) AS handled_at FROM service_requests WHERE id = {id}")
            .select_one()
            .await?;
        let handled_at: Option<String> = match updated {
            Some(r) => r.try_get("handled_at")?,
            None => None,
        };
        Ok(handled_at)
    })
    .await?;

    Ok(Json(Handled {
        id,
        status: target,
        handled_by: user_id,
        handled_at,
    }))
}

/// POST /branches/{branch}/service-requests/{id}/acknowledge — `pending` → `acknowledged`.
pub async fn acknowledge(
    Authenticated(user): Authenticated<User>,
    Params(BranchParam { branch }): Params<BranchParam>,
    Params(RequestIdParam { id }): Params<RequestIdParam>,
) -> laravel::Result<Json<Handled>> {
    transition(
        user.id,
        branch,
        id,
        "acknowledged",
        &["pending"],
        "request_not_pending",
        "Yêu cầu đã được tiếp nhận hoặc đã xử lý.",
    )
    .await
}

/// POST /branches/{branch}/service-requests/{id}/resolve — `pending`/`acknowledged` → `resolved`.
pub async fn resolve(
    Authenticated(user): Authenticated<User>,
    Params(BranchParam { branch }): Params<BranchParam>,
    Params(RequestIdParam { id }): Params<RequestIdParam>,
) -> laravel::Result<Json<Handled>> {
    transition(
        user.id,
        branch,
        id,
        "resolved",
        &OPEN_STATUSES,
        "request_resolved",
        "Yêu cầu đã được xử lý xong.",
    )
    .await
}

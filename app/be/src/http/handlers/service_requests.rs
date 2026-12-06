//! Khách gửi yêu cầu tới nhân viên (G-01): xem `.specify/specs/G-01/plan.md`.
//! Mỗi loại yêu cầu chỉ có 1 bản đang mở trên một bàn tại một thời điểm, chống spam 30 giây theo loại,
//! và áp rate limit chung theo phiên để chặn lạm dụng diện rộng. Xử lý yêu cầu (nhân viên) thuộc G-03.
use laravel::db;
use laravel::prelude::*;
use laravel::rate_limit::{self, Limit};
use laravel::time::Timestamp;
use laravel::validation::ValidRequest;
use serde::{Deserialize, Serialize};

use crate::http::error::ApiError;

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
    status: String,
}

async fn find_session(token: &str) -> laravel::Result<Session> {
    let row = db::query!("SELECT id, status FROM table_sessions WHERE token = {token}")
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

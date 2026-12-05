//! Quy ước lỗi JSON của API: `{ "code", "message", "errors"? }` (xem docs/yeu-cau-phi-chuc-nang.md).

use std::fmt;

use laravel::Error as FrameworkError;
use laravel::errors::Errors;
use laravel::http::{Request, Response};
use laravel::prelude::*;
use laravel::rate_limit::TooManyAttempts;
use laravel::validation::InvalidInput;
use serde::Serialize;
use serde_json::{Map, Value};

pub const VALIDATION_FAILED: &str = "validation_failed";
pub const UNAUTHENTICATED: &str = "unauthenticated";
pub const INVALID_CREDENTIALS: &str = "invalid_credentials";
pub const FORBIDDEN: &str = "forbidden";
pub const NOT_FOUND: &str = "not_found";
pub const METHOD_NOT_ALLOWED: &str = "method_not_allowed";
pub const CONFLICT: &str = "conflict";
pub const TOO_MANY_REQUESTS: &str = "too_many_requests";
pub const SERVER_ERROR: &str = "server_error";

const CLIENT_ERROR: &str = "bad_request";

/// Lỗi nghiệp vụ có mã riêng; dựng bằng `ApiError::abort(..)` (trả về `laravel::Error`).
#[derive(Debug, Clone)]
pub struct ApiError {
    pub status: u16,
    pub code: String,
    pub message: String,
}

impl ApiError {
    /// Lỗi nghiệp vụ: `return Err(ApiError::abort(409, "table_closed", "Bàn đã đóng."))`.
    pub fn abort(status: u16, code: impl Into<String>, message: impl Into<String>) -> laravel::Error {
        let error = Self {
            status,
            code: code.into(),
            message: message.into(),
        };
        laravel::Error::new(status, error)
    }

    pub fn conflict(message: impl Into<String>) -> laravel::Error {
        Self::abort(409, CONFLICT, message)
    }

    pub fn forbidden(message: impl Into<String>) -> laravel::Error {
        Self::abort(403, FORBIDDEN, message)
    }

    pub fn not_found(message: impl Into<String>) -> laravel::Error {
        Self::abort(404, NOT_FOUND, message)
    }
}

impl fmt::Display for ApiError {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str(&self.message)
    }
}

impl std::error::Error for ApiError {}

/// Mã lỗi chung và thông báo tiếng Việt mặc định theo trạng thái HTTP.
fn default_for(status: u16) -> (&'static str, &'static str) {
    match status {
        401 => (UNAUTHENTICATED, "Bạn chưa đăng nhập."),
        403 => (FORBIDDEN, "Bạn không có quyền thực hiện thao tác này."),
        404 => (NOT_FOUND, "Không tìm thấy."),
        405 => (METHOD_NOT_ALLOWED, "Phương thức không được hỗ trợ."),
        409 => (CONFLICT, "Thao tác xung đột với trạng thái hiện tại."),
        422 => (VALIDATION_FAILED, "Dữ liệu không hợp lệ."),
        429 => (TOO_MANY_REQUESTS, "Bạn thao tác quá nhanh, vui lòng thử lại sau."),
        500..=599 => (SERVER_ERROR, "Hệ thống đang gặp sự cố, vui lòng thử lại sau."),
        _ => (CLIENT_ERROR, "Yêu cầu không hợp lệ."),
    }
}

#[derive(Serialize)]
struct Body {
    code: String,
    message: String,
    #[serde(skip_serializing_if = "Option::is_none")]
    errors: Option<Map<String, Value>>,
}

fn build(error: &FrameworkError) -> (u16, Body) {
    let status = error.status().as_u16();
    let (code, message) = default_for(status);

    if let Some(api) = error.downcast_ref::<ApiError>() {
        return (
            status,
            Body {
                code: api.code.clone(),
                message: api.message.clone(),
                errors: None,
            },
        );
    }

    if let Some(throttled) = error.downcast_ref::<TooManyAttempts>() {
        let seconds = throttled.retry_after().as_millis().div_ceil(1_000).max(1);
        return (
            status,
            Body {
                code: TOO_MANY_REQUESTS.into(),
                message: format!("Bạn đã thử quá nhiều lần, vui lòng thử lại sau {seconds} giây."),
                errors: None,
            },
        );
    }

    if let Some(input) = error.downcast_ref::<InvalidInput>() {
        let errors: Map<String, Value> = input
            .errors()
            .iter()
            .map(|(field, messages)| (field.clone(), Value::from(messages.clone())))
            .collect();
        return (
            status,
            Body {
                code: VALIDATION_FAILED.into(),
                message: message.into(),
                errors: Some(errors),
            },
        );
    }

    (
        status,
        Body {
            code: code.into(),
            message: message.into(),
            errors: None,
        },
    )
}

fn is_api(request: &Request) -> bool {
    request.expects_json() || request.path().starts_with("/api")
}

/// Đăng ký trong `Application::configure().with_errors(...)`: chuẩn hóa mọi lỗi của API.
pub fn configure(errors: &mut Errors) {
    errors.respond(|response: Response, error: &FrameworkError, request: &Request| {
        if !is_api(request) {
            return response;
        }

        let (status, body) = build(error);
        let status = StatusCode::from_u16(status).unwrap_or(StatusCode::INTERNAL_SERVER_ERROR);

        let mut normalized = (status, Json(body)).into_response();
        // Giữ Retry-After / X-RateLimit-* mà framework gắn cho phản hồi 429.
        for (name, value) in response.headers() {
            if name == "retry-after" || name.as_str().starts_with("x-ratelimit-") {
                normalized.headers_mut().insert(name.clone(), value.clone());
            }
        }
        normalized
    });
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn loi_nghiep_vu_giu_ma_va_thong_bao_rieng() {
        let (status, body) = build(&ApiError::abort(409, "table_closed", "Bàn đã đóng."));

        assert_eq!(status, 409);
        assert_eq!(body.code, "table_closed");
        assert_eq!(body.message, "Bàn đã đóng.");
        assert!(body.errors.is_none());
    }

    #[test]
    fn ham_dung_san_dung_ma_chung() {
        let (status, body) = build(&ApiError::forbidden("Chỉ Owner được duyệt."));
        assert_eq!((status, body.code.as_str()), (403, FORBIDDEN));

        let (status, body) = build(&ApiError::conflict("Trùng."));
        assert_eq!((status, body.code.as_str()), (409, CONFLICT));

        let (status, body) = build(&ApiError::not_found("Không có bàn."));
        assert_eq!((status, body.code.as_str()), (404, NOT_FOUND));
    }

    #[test]
    fn loi_nhap_lieu_co_thong_bao_theo_truong() {
        let input = InvalidInput::new()
            .with("email", "Email sai.")
            .with("email", "Email trùng.");
        let (status, body) = build(&laravel::Error::new(422, input));

        assert_eq!(status, 422);
        assert_eq!(body.code, VALIDATION_FAILED);
        assert_eq!(
            body.errors.unwrap()["email"],
            serde_json::json!(["Email sai.", "Email trùng."])
        );
    }

    #[test]
    fn loi_he_thong_khong_lo_chi_tiet_noi_bo() {
        let (status, body) = build(&laravel::Error::msg("SELECT * FROM users: connection refused"));

        assert_eq!(status, 500);
        assert_eq!(body.code, SERVER_ERROR);
        assert!(!body.message.contains("SELECT"));
    }

    #[test]
    fn ma_chung_theo_trang_thai() {
        for (status, code) in [
            (401, UNAUTHENTICATED),
            (429, TOO_MANY_REQUESTS),
            (405, METHOD_NOT_ALLOWED),
        ] {
            assert_eq!(default_for(status).0, code);
        }
    }
}

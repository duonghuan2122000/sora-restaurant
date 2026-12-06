//! Menu khách (E-11): chi nhánh suy ra từ token phiên (BR-15), kết quả cache theo chi nhánh.
use laravel::db;
use laravel::prelude::*;

use crate::http::error::ApiError;
use crate::services::menu_cache::{self, CustomerMenu};

/// GET /customer/sessions/{token}/menu
pub async fn show(Params(token): Params<String>) -> laravel::Result<Json<CustomerMenu>> {
    let session = db::query!("SELECT branch_id, status FROM table_sessions WHERE token = {token}")
        .select_one()
        .await?;
    let Some(session) = session else {
        return Err(ApiError::abort(
            404,
            "invalid_session_token",
            "Phiên không hợp lệ, vui lòng quét lại mã QR.",
        ));
    };
    if session.try_get::<String>("status")? != "open" {
        return Err(ApiError::abort(409, "session_closed", "Phiên đã đóng."));
    }
    let bid: i64 = session.try_get("branch_id")?;
    Ok(Json(menu_cache::for_branch(bid).await?))
}

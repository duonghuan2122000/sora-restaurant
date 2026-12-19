//! Menu khách (E-11): chi nhánh suy ra từ token phiên (BR-15), kết quả cache theo chi nhánh.
//! Menu chỉ xem theo mã chi nhánh cho QR chung (D-09), không cần phiên bàn.
use laravel::db;
use laravel::prelude::*;
use serde::Serialize;

use crate::http::error::ApiError;
use crate::services::menu_cache::{self, CustomerMenu, MenuCategory};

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

#[derive(Serialize)]
struct BranchInfo {
    id: i64,
    code: String,
    name: String,
}

#[derive(Serialize)]
pub struct BranchMenu {
    branch: BranchInfo,
    categories: Vec<MenuCategory>,
}

/// GET /customer/branches/{code}/menu — menu chỉ xem của chi nhánh mang mã `code` (QR chung, D-09).
pub async fn branch_menu(Params(code): Params<String>) -> laravel::Result<Json<BranchMenu>> {
    let row = db::query!("SELECT id, code, name, status FROM branches WHERE code = {code}")
        .select_one()
        .await?;
    let Some(row) = row else {
        return Err(ApiError::abort(
            404,
            "invalid_branch_code",
            "Mã QR không còn hiệu lực, vui lòng gọi nhân viên.",
        ));
    };
    if row.try_get::<String>("status")? != "active" {
        return Err(ApiError::abort(
            409,
            "branch_unavailable",
            "Chi nhánh hiện chưa mở để phục vụ, vui lòng gọi nhân viên.",
        ));
    }
    let id: i64 = row.try_get("id")?;
    let menu = menu_cache::for_branch(id).await?;
    Ok(Json(BranchMenu {
        branch: BranchInfo {
            id,
            code: row.try_get("code")?,
            name: row.try_get("name")?,
        },
        categories: menu.categories,
    }))
}

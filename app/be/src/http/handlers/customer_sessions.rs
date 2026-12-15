//! Khách quét QR mở hoặc tham gia phiên bàn (F-02): xem `.specify/specs/F-02/contracts/scan.md`.
//! Chi nhánh/bàn chỉ được xác định qua `tables.qr_token` (BR-15) — không nhận mã chi nhánh từ client.
use laravel::db;
use laravel::prelude::*;
use serde::Serialize;

use crate::http::error::ApiError;
use crate::services::table_sessions::new_token;

struct Table {
    id: i64,
    branch_id: i64,
    name: String,
    active: bool,
}

struct Branch {
    id: i64,
    code: String,
    name: String,
    status: String,
}

#[derive(Serialize)]
pub struct SessionView {
    token: String,
    status: String,
}

#[derive(Serialize)]
pub struct BranchView {
    id: i64,
    code: String,
    name: String,
}

#[derive(Serialize)]
pub struct TableView {
    id: i64,
    name: String,
}

#[derive(Serialize)]
pub struct ScanResponse {
    branch: BranchView,
    table: TableView,
    session: SessionView,
    joined: bool,
}

async fn find_table(token: &str) -> laravel::Result<Table> {
    let row = db::query!("SELECT id, branch_id, name, active FROM tables WHERE qr_token = {token}")
        .select_one()
        .await?;
    let Some(row) = row else {
        return Err(ApiError::abort(
            404,
            "invalid_qr_token",
            "Mã QR không hợp lệ hoặc đã hết hiệu lực, vui lòng gọi nhân viên.",
        ));
    };
    Ok(Table {
        id: row.try_get("id")?,
        branch_id: row.try_get("branch_id")?,
        name: row.try_get("name")?,
        active: row.try_get("active")?,
    })
}

async fn find_branch(id: i64) -> laravel::Result<Branch> {
    let row = db::query!("SELECT id, code, name, status FROM branches WHERE id = {id}")
        .select_one()
        .await?;
    let Some(row) = row else {
        // Không thể xảy ra ở điều kiện bình thường (branch_id là khóa ngoại); giữ lỗi rõ thay vì panic.
        return Err(ApiError::abort(
            404,
            "invalid_qr_token",
            "Mã QR không hợp lệ hoặc đã hết hiệu lực, vui lòng gọi nhân viên.",
        ));
    };
    Ok(Branch {
        id: row.try_get("id")?,
        code: row.try_get("code")?,
        name: row.try_get("name")?,
        status: row.try_get("status")?,
    })
}

/// Phiên `open` hiện có của bàn, khóa dòng trong transaction để tránh tạo trùng khi nhiều yêu cầu
/// đến gần như đồng thời (kịch bản chấp nhận 3 của spec.md).
async fn open_session_for_update(table_id: i64) -> laravel::Result<Option<String>> {
    let row = db::query!(
        "SELECT token FROM table_sessions WHERE status = 'open' AND (table_id = {table_id} \
         OR id IN (SELECT session_id FROM session_tables WHERE table_id = {table_id})) FOR UPDATE"
    )
    .select_one()
    .await?;
    match row {
        Some(row) => Ok(Some(row.try_get("token")?)),
        None => Ok(None),
    }
}

pub(crate) async fn create_session(branch_id: i64, table_id: i64) -> laravel::Result<String> {
    for _ in 0..3 {
        let token = new_token();
        let result = db::query!(
            "INSERT INTO table_sessions (branch_id, table_id, token, status, opened_at, created_at, updated_at) \
             VALUES ({branch_id}, {table_id}, {token}, 'open', NOW(), NOW(), NOW())"
        )
        .insert()
        .await;
        match result {
            Ok(_) => return Ok(token),
            Err(error) => {
                // Token trùng là trường hợp cực hiếm (24 ký tự ngẫu nhiên); thử token khác.
                let clash = db::query!("SELECT id FROM table_sessions WHERE token = {token}")
                    .select()
                    .await?;
                if clash.is_empty() {
                    return Err(error);
                }
            }
        }
    }
    Err(ApiError::abort(
        500,
        "token_failed",
        "Không mở được phiên, hãy thử quét lại.",
    ))
}

/// POST /customer/scan/{token} — `{token}` là `tables.qr_token` đọc từ mã QR.
pub async fn scan(Params(token): Params<String>) -> laravel::Result<(StatusCode, Json<ScanResponse>)> {
    let table = find_table(&token).await?;
    if !table.active {
        return Err(ApiError::abort(
            409,
            "table_inactive",
            "Bàn đang tạm ngưng sử dụng, vui lòng gọi nhân viên.",
        ));
    }
    let branch = find_branch(table.branch_id).await?;
    if branch.status != "active" {
        return Err(ApiError::abort(
            409,
            "branch_unavailable",
            "Chi nhánh hiện chưa mở để phục vụ, vui lòng gọi nhân viên.",
        ));
    }

    let (session_token, joined) = db::transaction(async |_tx| {
        if let Some(existing) = open_session_for_update(table.id).await? {
            return laravel::Result::Ok((existing, true));
        }
        let created = create_session(branch.id, table.id).await?;
        laravel::Result::Ok((created, false))
    })
    .await?;

    let status = if joined { StatusCode::OK } else { StatusCode::CREATED };
    Ok((
        status,
        Json(ScanResponse {
            branch: BranchView {
                id: branch.id,
                code: branch.code,
                name: branch.name,
            },
            table: TableView {
                id: table.id,
                name: table.name,
            },
            session: SessionView {
                token: session_token,
                status: "open".to_owned(),
            },
            joined,
        }),
    ))
}

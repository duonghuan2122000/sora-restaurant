//! S-07: danh sách phiên bàn + đóng bàn. Quyền vai trò + chi nhánh đã kiểm bởi middleware ở `routes/web.rs`.
use laravel::auth::Authenticated;
use laravel::db;
use laravel::prelude::*;
use serde::{Deserialize, Serialize};
use serde_json::json;

use crate::audit::{self, AuditEntry};
use crate::http::error::ApiError;
use crate::http::middleware::branches::BranchParam;
use crate::models::User;

#[derive(Serialize)]
pub struct SessionRow {
    id: i64,
    table_name: String,
    status: String,
    opened_at: Option<String>,
    closed_at: Option<String>,
    items_total: i64,
}

fn row(r: &laravel::db::AnyRow) -> laravel::Result<SessionRow> {
    Ok(SessionRow {
        id: r.try_get("id")?,
        table_name: r.try_get("table_name")?,
        status: r.try_get("status")?,
        opened_at: r.try_get("opened_at")?,
        closed_at: r.try_get("closed_at")?,
        items_total: r.try_get("items_total")?,
    })
}

/// GET /branches/{branch}/sessions — phiên đang mở + phiên đóng trong 10 phút gần nhất (cửa sổ mở lại).
pub async fn index(Params(BranchParam { branch }): Params<BranchParam>) -> laravel::Result<Json<Vec<SessionRow>>> {
    let rows = db::query!(
        "SELECT s.id, s.status, t.name AS table_name, s.items_total, \
         CAST(s.opened_at AS CHAR) AS opened_at, CAST(s.closed_at AS CHAR) AS closed_at \
         FROM table_sessions s JOIN tables t ON t.id = s.table_id \
         WHERE s.branch_id = {branch} AND (s.status = 'open' \
           OR (s.status = 'closed' AND s.closed_at >= NOW() - INTERVAL 10 MINUTE)) \
         ORDER BY s.opened_at, s.id"
    )
    .select()
    .await?;
    Ok(Json(rows.iter().map(row).collect::<laravel::Result<Vec<_>>>()?))
}

#[derive(Deserialize)]
pub struct SessionParam {
    id: i64,
}

#[laravel::query]
pub struct CloseQuery {
    /// `force=true`: vẫn đóng dù còn món Chờ xác nhận/Đang làm (món đó bị hủy).
    force: Option<bool>,
}

/// POST /branches/{branch}/sessions/{id}/close — 409 `session_has_pending_items` nếu còn món chưa xong và không `force`.
pub async fn close(
    Authenticated(user): Authenticated<User>,
    Params(BranchParam { branch }): Params<BranchParam>,
    Params(SessionParam { id }): Params<SessionParam>,
    Query(q): Query<CloseQuery>,
) -> laravel::Result<Json<SessionRow>> {
    db::transaction(async |_tx| {
        // Khóa phiên để hai người đóng cùng lúc chỉ một người thắng.
        let Some(s) = db::query!("SELECT status FROM table_sessions WHERE id = {id} AND branch_id = {branch} FOR UPDATE")
            .select_one()
            .await?
        else {
            return laravel::Result::Err(ApiError::not_found("Không tìm thấy phiên bàn."));
        };
        if s.try_get::<String>("status")? != "open" {
            return Err(ApiError::abort(409, "session_closed", "Phiên bàn đã đóng."));
        }
        let unfinished = db::query!(
            "SELECT COUNT(*) FROM order_items i JOIN order_batches b ON b.id = i.batch_id \
             WHERE b.session_id = {id} AND i.status IN ('pending', 'cooking')"
        )
        .scalar::<i64>()
        .await?
        .unwrap_or(0);
        if unfinished > 0 && !q.force.unwrap_or(false) {
            return Err(ApiError::abort(
                409,
                "session_has_pending_items",
                format!("Còn {unfinished} món chờ xác nhận/đang làm."),
            ));
        }
        if unfinished > 0 {
            db::query!(
                "UPDATE order_items i JOIN order_batches b ON b.id = i.batch_id \
                 SET i.status = 'cancelled', i.updated_at = NOW() \
                 WHERE b.session_id = {id} AND i.status IN ('pending', 'cooking')"
            )
            .update()
            .await?;
        }
        // Doanh thu = giá trị món đã phục vụ (BR doanh thu).
        db::query!(
            "UPDATE table_sessions SET status = 'closed', closed_at = NOW(), closed_by = {user.id}, updated_at = NOW(), \
             items_total = (SELECT COALESCE(SUM(i.line_total), 0) FROM order_items i \
               JOIN order_batches b ON b.id = i.batch_id WHERE b.session_id = {id} AND i.status = 'served') \
             WHERE id = {id}"
        )
        .update()
        .await?;
        audit::record(
            AuditEntry::new("session.close", "table_session")
                .user(user.id)
                .branch(branch)
                .entity_id(id)
                .before(json!({"status": "open"}))
                .after(json!({"status": "closed", "forced_items": unfinished})),
        )
        .await?;
        laravel::Result::Ok(())
    })
    .await?;

    let r = db::query!(
        "SELECT s.id, s.status, t.name AS table_name, s.items_total, \
         CAST(s.opened_at AS CHAR) AS opened_at, CAST(s.closed_at AS CHAR) AS closed_at \
         FROM table_sessions s JOIN tables t ON t.id = s.table_id WHERE s.id = {id}"
    )
    .select_one()
    .await?;
    Ok(Json(row(&r.expect("vừa cập nhật"))?))
}

//! S-07: danh sách phiên bàn + đóng bàn. Quyền vai trò + chi nhánh đã kiểm bởi middleware ở `routes/web.rs`.
use laravel::auth::Authenticated;
use laravel::db;
use laravel::prelude::*;
use laravel::validation::InvalidInput;
use serde::{Deserialize, Serialize};
use serde_json::json;

use crate::audit::{self, AuditEntry};
use crate::events::{TableSessionMoved, notify_session_closed};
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
    let token = db::transaction(async |_tx| {
        // Khóa phiên để hai người đóng cùng lúc chỉ một người thắng.
        let Some(s) = db::query!("SELECT status, token FROM table_sessions WHERE id = {id} AND branch_id = {branch} FOR UPDATE")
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
                 SET i.status = 'cancelled', i.cancel_reason = 'Đóng bàn', i.cancelled_by = {user.id}, \
                     i.cancelled_at = NOW(), i.updated_at = NOW() \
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
        let token: String = s.try_get("token")?;
        laravel::Result::Ok(token)
    })
    .await?;
    // RT-07: chỉ phát sau khi đã commit.
    notify_session_closed(token).await;

    let r = db::query!(
        "SELECT s.id, s.status, t.name AS table_name, s.items_total, \
         CAST(s.opened_at AS CHAR) AS opened_at, CAST(s.closed_at AS CHAR) AS closed_at \
         FROM table_sessions s JOIN tables t ON t.id = s.table_id WHERE s.id = {id}"
    )
    .select_one()
    .await?;
    Ok(Json(row(&r.expect("vừa cập nhật"))?))
}

/// POST /branches/{branch}/sessions/{id}/reopen — mở lại phiên đã đóng trong 10 phút (S-08, Manager/Owner).
/// 409 `session_not_closed` | `reopen_window_expired` | `table_has_open_session` (BR-15: một bàn một phiên mở).
pub async fn reopen(
    Authenticated(user): Authenticated<User>,
    Params(BranchParam { branch }): Params<BranchParam>,
    Params(SessionParam { id }): Params<SessionParam>,
) -> laravel::Result<Json<SessionRow>> {
    db::transaction(async |_tx| {
        let Some(s) = db::query!(
            "SELECT table_id, status, (closed_at >= NOW() - INTERVAL 10 MINUTE) AS in_window \
             FROM table_sessions WHERE id = {id} AND branch_id = {branch} FOR UPDATE"
        )
        .select_one()
        .await?
        else {
            return laravel::Result::Err(ApiError::not_found("Không tìm thấy phiên bàn."));
        };
        if s.try_get::<String>("status")? != "closed" {
            return Err(ApiError::abort(409, "session_not_closed", "Phiên bàn chưa đóng."));
        }
        if s.try_get::<Option<i64>>("in_window")?.unwrap_or(0) == 0 {
            return Err(ApiError::abort(
                409,
                "reopen_window_expired",
                "Đã quá 10 phút kể từ khi đóng bàn.",
            ));
        }
        let table_id: i64 = s.try_get("table_id")?;
        let open = db::query!("SELECT COUNT(*) FROM table_sessions WHERE table_id = {table_id} AND status = 'open'")
            .scalar::<i64>()
            .await?
            .unwrap_or(0);
        if open > 0 {
            return Err(ApiError::abort(
                409,
                "table_has_open_session",
                "Bàn đang có phiên mở khác.",
            ));
        }
        db::query!(
            "UPDATE table_sessions SET status = 'open', closed_at = NULL, closed_by = NULL, items_total = 0, \
             updated_at = NOW() WHERE id = {id}"
        )
        .update()
        .await?;
        audit::record(
            AuditEntry::new("session.reopen", "table_session")
                .user(user.id)
                .branch(branch)
                .entity_id(id)
                .before(json!({"status": "closed"}))
                .after(json!({"status": "open"})),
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

/// POST /branches/{branch}/sessions/{id}/move — chuyển phiên sang bàn trống cùng chi nhánh (S-16). Body `{"table_id": N}`.
/// 422 `table_id` (thiếu/không thuộc chi nhánh/bàn tắt) | 409 `session_closed` | `table_has_open_session` (bàn đích có khách).
pub async fn move_table(
    Authenticated(user): Authenticated<User>,
    Params(BranchParam { branch }): Params<BranchParam>,
    Params(SessionParam { id }): Params<SessionParam>,
    Json(body): Json<serde_json::Value>,
) -> laravel::Result<Json<SessionRow>> {
    let invalid = |m: &str| laravel::Error::new(422, InvalidInput::new().with("table_id", m));
    let target = body
        .get("table_id")
        .and_then(|v| v.as_i64())
        .ok_or_else(|| invalid("Bàn đích là bắt buộc."))?;
    let (token, from) = db::transaction(async |_tx| {
        let Some(s) = db::query!(
            "SELECT table_id, status, token FROM table_sessions WHERE id = {id} AND branch_id = {branch} FOR UPDATE"
        )
        .select_one()
        .await?
        else {
            return laravel::Result::Err(ApiError::not_found("Không tìm thấy phiên bàn."));
        };
        if s.try_get::<String>("status")? != "open" {
            return Err(ApiError::abort(409, "session_closed", "Phiên bàn đã đóng."));
        }
        let from: i64 = s.try_get("table_id")?;
        // Khóa bàn đích để hai lần chuyển cùng lúc vào một bàn chỉ một lần thắng.
        let Some(t) = db::query!("SELECT active FROM tables WHERE id = {target} AND branch_id = {branch} FOR UPDATE")
            .select_one()
            .await?
        else {
            return Err(invalid("Bàn đích không thuộc chi nhánh này."));
        };
        if t.try_get::<i64>("active")? == 0 {
            return Err(invalid("Bàn đích đang tắt."));
        }
        let open = db::query!("SELECT COUNT(*) FROM table_sessions WHERE table_id = {target} AND status = 'open'")
            .scalar::<i64>()
            .await?
            .unwrap_or(0);
        if open > 0 {
            return Err(ApiError::abort(
                409,
                "table_has_open_session",
                "Bàn đích đang có khách.",
            ));
        }
        db::query!("UPDATE table_sessions SET table_id = {target}, updated_at = NOW() WHERE id = {id}")
            .update()
            .await?;
        audit::record(
            AuditEntry::new("session.move", "table_session")
                .user(user.id)
                .branch(branch)
                .entity_id(id)
                .before(json!({"table_id": from}))
                .after(json!({"table_id": target})),
        )
        .await?;
        laravel::Result::Ok((s.try_get::<String>("token")?, from))
    })
    .await?;

    let r = db::query!(
        "SELECT s.id, s.status, t.name AS table_name, s.items_total, \
         CAST(s.opened_at AS CHAR) AS opened_at, CAST(s.closed_at AS CHAR) AS closed_at \
         FROM table_sessions s JOIN tables t ON t.id = s.table_id WHERE s.id = {id}"
    )
    .select_one()
    .await?;
    let session = row(&r.expect("vừa cập nhật"))?;
    // RT-07: khách đang mở trang ở bàn cũ được báo và chuyển theo.
    if let Err(error) = (TableSessionMoved {
        from_table_id: from,
        table_id: target,
        table_name: session.table_name.clone(),
        session_token: token,
    })
    .dispatch()
    .await
    {
        laravel::report(error);
    }
    Ok(Json(session))
}

/// POST /branches/{branch}/sessions/{id}/merge — gộp phiên nguồn vào phiên `{id}` (S-18). Body `{"source_session_id": N}`.
/// 422 `source_session_id` (thiếu/trùng đích/không thuộc chi nhánh) | 409 `session_closed` (một trong hai phiên đã đóng).
pub async fn merge(
    Authenticated(user): Authenticated<User>,
    Params(BranchParam { branch }): Params<BranchParam>,
    Params(SessionParam { id }): Params<SessionParam>,
    Json(body): Json<serde_json::Value>,
) -> laravel::Result<Json<SessionRow>> {
    let invalid = |m: &str| laravel::Error::new(422, InvalidInput::new().with("source_session_id", m));
    let source = body
        .get("source_session_id")
        .and_then(|v| v.as_i64())
        .ok_or_else(|| invalid("Phiên nguồn là bắt buộc."))?;
    if source == id {
        return Err(invalid("Không thể gộp một phiên vào chính nó."));
    }
    db::transaction(async |_tx| {
        // Khóa theo thứ tự id tăng để hai lần gộp chéo nhau không deadlock.
        let (lo, hi) = (id.min(source), id.max(source));
        let rows = db::query!(
            "SELECT id, table_id, status FROM table_sessions WHERE id IN ({lo}, {hi}) AND branch_id = {branch} \
             ORDER BY id FOR UPDATE"
        )
        .select()
        .await?;
        let find = |sid: i64| rows.iter().find(|r| r.try_get::<i64>("id").is_ok_and(|v| v == sid));
        let Some(target_row) = find(id) else {
            return laravel::Result::Err(ApiError::not_found("Không tìm thấy phiên bàn."));
        };
        let Some(source_row) = find(source) else {
            return Err(invalid("Phiên nguồn không thuộc chi nhánh này."));
        };
        if target_row.try_get::<String>("status")? != "open" || source_row.try_get::<String>("status")? != "open" {
            return Err(ApiError::abort(409, "session_closed", "Phiên bàn đã đóng."));
        }
        let source_table: i64 = source_row.try_get("table_id")?;
        db::query!("UPDATE order_batches SET session_id = {id}, updated_at = NOW() WHERE session_id = {source}")
            .update()
            .await?;
        db::query!("UPDATE service_requests SET session_id = {id}, updated_at = NOW() WHERE session_id = {source}")
            .update()
            .await?;
        db::query!("UPDATE session_tables SET session_id = {id}, updated_at = NOW() WHERE session_id = {source}")
            .update()
            .await?;
        db::query!(
            "INSERT INTO session_tables (session_id, table_id, created_at, updated_at) \
             VALUES ({id}, {source_table}, NOW(), NOW())"
        )
        .insert()
        .await?;
        // Món đã sang phiên đích nên phiên nguồn có items_total = 0, không tính doanh thu hai lần.
        db::query!(
            "UPDATE table_sessions SET status = 'closed', closed_at = NOW(), closed_by = {user.id}, items_total = 0, \
             updated_at = NOW() WHERE id = {source}"
        )
        .update()
        .await?;
        audit::record(
            AuditEntry::new("session.merge", "table_session")
                .user(user.id)
                .branch(branch)
                .entity_id(id)
                .before(json!({"source_session_id": source}))
                .after(json!({"merged_table_id": source_table})),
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

#[derive(Deserialize)]
pub struct TableParam {
    table: i64,
}

/// POST /branches/{branch}/tables/{table}/open-session — mở phiên thủ công cho bàn trống (S-14), không body → 201 `SessionRow`.
/// 404 bàn không thuộc chi nhánh | 409 `table_inactive` | `table_has_open_session` (BR-15, gồm bàn đã gộp vào phiên khác).
pub async fn open(
    Authenticated(user): Authenticated<User>,
    Params(BranchParam { branch }): Params<BranchParam>,
    Params(TableParam { table }): Params<TableParam>,
) -> laravel::Result<(StatusCode, Json<SessionRow>)> {
    let id = db::transaction(async |_tx| {
        // Khóa bàn để hai nhân viên mở cùng lúc chỉ một người thắng.
        let Some(t) = db::query!("SELECT active FROM tables WHERE id = {table} AND branch_id = {branch} FOR UPDATE")
            .select_one()
            .await?
        else {
            return laravel::Result::Err(ApiError::not_found("Không tìm thấy bàn."));
        };
        if t.try_get::<i64>("active")? == 0 {
            return Err(ApiError::abort(409, "table_inactive", "Bàn đang tạm ngưng sử dụng."));
        }
        let open = db::query!(
            "SELECT COUNT(*) FROM table_sessions WHERE status = 'open' AND (table_id = {table} \
             OR id IN (SELECT session_id FROM session_tables WHERE table_id = {table}))"
        )
        .scalar::<i64>()
        .await?
        .unwrap_or(0);
        if open > 0 {
            return Err(ApiError::abort(409, "table_has_open_session", "Bàn đang có khách."));
        }
        let token = super::customer_sessions::create_session(branch, table).await?;
        let id = db::query!("SELECT id FROM table_sessions WHERE token = {token}")
            .scalar::<i64>()
            .await?
            .expect("vừa tạo");
        audit::record(
            AuditEntry::new("session.open", "table_session")
                .user(user.id)
                .branch(branch)
                .entity_id(id)
                .after(json!({"table_id": table, "source": "staff"})),
        )
        .await?;
        laravel::Result::Ok(id)
    })
    .await?;

    let r = db::query!(
        "SELECT s.id, s.status, t.name AS table_name, s.items_total, \
         CAST(s.opened_at AS CHAR) AS opened_at, CAST(s.closed_at AS CHAR) AS closed_at \
         FROM table_sessions s JOIN tables t ON t.id = s.table_id WHERE s.id = {id}"
    )
    .select_one()
    .await?;
    Ok((StatusCode::CREATED, Json(row(&r.expect("vừa tạo"))?)))
}

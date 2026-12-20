//! Lịch chạy nền (E-12).
use crate::audit::{self, AuditEntry};
use crate::services::menu_cache;
use laravel::db;
use laravel::schedule::{self, Schedule};
use serde_json::json;

// Scheduler tính theo UTC; Việt Nam UTC+7 không có giờ mùa hè nên 17:00 UTC = 00:00 giờ VN.
#[schedule::tasks]
fn schedule(schedule: &mut Schedule) {
    schedule.call(reopen_sold_out).daily_at("17:00");
    schedule.call(stale_sessions).hourly();
}

/// Mở bán lại mọi món Tạm hết đã bật cờ "tự mở bán lại vào đầu ngày mai".
pub async fn reopen_sold_out() -> laravel::Result<()> {
    let branches = db::query!("SELECT DISTINCT branch_id FROM branch_item_overrides WHERE reopen_next_day = 1")
        .select()
        .await?;
    db::query!(
        "UPDATE branch_item_overrides SET sold_out = 0, reopen_next_day = 0, updated_at = CURRENT_TIMESTAMP \
         WHERE reopen_next_day = 1"
    )
    .update()
    .await?;
    for row in branches {
        menu_cache::bump(Some(row.try_get("branch_id")?)).await?;
    }
    Ok(())
}

/// BR-11: phiên mở quá 6 giờ không có lượt gọi mới. Chưa có món (kể cả đã hủy hết) → tự đóng; có món → chỉ cảnh báo
/// trong nhật ký (tối đa một lần mỗi 6 giờ cho mỗi phiên), không tự đóng.
pub async fn stale_sessions() -> laravel::Result<()> {
    let rows = db::query!(
        "SELECT s.id, s.branch_id, s.token, \
           EXISTS(SELECT 1 FROM order_items i JOIN order_batches b ON b.id = i.batch_id \
                  WHERE b.session_id = s.id AND i.status <> 'cancelled') AS has_items \
         FROM table_sessions s WHERE s.status = 'open' \
           AND GREATEST(COALESCE(s.opened_at, s.created_at), \
                        COALESCE((SELECT MAX(b.created_at) FROM order_batches b WHERE b.session_id = s.id), '1970-01-02')) \
               < NOW() - INTERVAL 6 HOUR"
    )
    .select()
    .await?;
    for r in rows {
        let (id, branch): (i64, i64) = (r.try_get("id")?, r.try_get("branch_id")?);
        if r.try_get::<i64>("has_items")? == 0 {
            db::query!(
                "UPDATE table_sessions SET status = 'closed', closed_at = NOW(), updated_at = NOW() WHERE id = {id}"
            )
            .update()
            .await?;
            audit::record(
                AuditEntry::new("session.auto_close", "table_session")
                    .branch(branch)
                    .entity_id(id)
                    .before(json!({"status": "open"}))
                    .after(json!({"status": "closed", "reason": "idle_6h"})),
            )
            .await?;
            crate::events::notify_session_closed(r.try_get("token")?).await;
        } else {
            let warned = db::query!(
                "SELECT COUNT(*) FROM audit_logs WHERE action = 'session.stale_warning' AND entity = 'table_session' \
                 AND entity_id = {id} AND at >= NOW() - INTERVAL 6 HOUR"
            )
            .scalar::<i64>()
            .await?
            .unwrap_or(0);
            if warned == 0 {
                audit::record(
                    AuditEntry::new("session.stale_warning", "table_session")
                        .branch(branch)
                        .entity_id(id)
                        .after(json!({"reason": "idle_6h_has_items"})),
                )
                .await?;
            }
        }
    }
    Ok(())
}

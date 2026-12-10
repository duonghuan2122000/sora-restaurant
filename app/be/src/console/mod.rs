//! Lịch chạy nền (E-12).
use laravel::db;
use laravel::schedule::{self, Schedule};

// Scheduler tính theo UTC; Việt Nam UTC+7 không có giờ mùa hè nên 17:00 UTC = 00:00 giờ VN.
#[schedule::tasks]
fn schedule(schedule: &mut Schedule) {
    schedule.call(reopen_sold_out).daily_at("17:00");
}

/// Mở bán lại mọi món Tạm hết đã bật cờ "tự mở bán lại vào đầu ngày mai".
pub async fn reopen_sold_out() -> laravel::Result<()> {
    db::query!(
        "UPDATE branch_item_overrides SET sold_out = 0, reopen_next_day = 0, updated_at = CURRENT_TIMESTAMP \
         WHERE reopen_next_day = 1"
    )
    .update()
    .await?;
    Ok(())
}

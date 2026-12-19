//! Sự kiện thử cho spike N-03: kiểm chứng đường API → queue → Reverb.
use laravel::event::Event;
use serde::Serialize;

#[derive(Event, Serialize)]
#[event(broadcast(public = "spike.reverb"))]
pub struct BroadcastSpikeQueued {
    pub message: String,
}

#[derive(Event, Serialize)]
#[event(broadcast(public = "spike.reverb", immediately))]
pub struct BroadcastSpikeImmediate {
    pub message: String,
}

/// Sự kiện thử cho spike N-05: phát lên kênh riêng tư `private-spike.private`.
#[derive(Event, Serialize)]
#[event(broadcast(private = "spike.private", immediately))]
pub struct BroadcastSpikePrivate {
    pub message: String,
}

/// RT-05: lượt gọi đã được xác nhận (nhân viên hoặc tự động) → KDS chi nhánh tải lại danh sách.
/// Phát ngay (`immediately`) để KDS nhận dưới 2 giây, không chờ queue worker.
#[derive(Event, Serialize)]
#[event(broadcast(private = "branch.{branch_id}.kitchen", immediately))]
pub struct OrderBatchConfirmed {
    pub branch_id: i64,
    pub batch_id: i64,
}

/// RT-05: món bị hủy (nhân viên/quản lý hoặc khách) → KDS chi nhánh tải lại danh sách.
#[derive(Event, Serialize)]
#[event(broadcast(private = "branch.{branch_id}.kitchen", immediately))]
pub struct OrderItemCancelled {
    pub branch_id: i64,
    pub batch_id: i64,
    pub item_id: i64,
}

/// Phát sự kiện lên kênh bếp; lỗi phát (vd. Reverb tạm lỗi) chỉ báo cáo, không làm hỏng thao tác đã lưu.
pub async fn notify_kitchen_batch_confirmed(branch_id: i64, batch_id: i64) {
    if let Err(error) = (OrderBatchConfirmed { branch_id, batch_id }).dispatch().await {
        laravel::report(error);
    }
}

/// Phát sự kiện hủy món lên kênh bếp; lỗi phát chỉ báo cáo, không làm hỏng thao tác đã lưu.
pub async fn notify_kitchen_item_cancelled(branch_id: i64, batch_id: i64, item_id: i64) {
    if let Err(error) = (OrderItemCancelled {
        branch_id,
        batch_id,
        item_id,
    })
    .dispatch()
    .await
    {
        laravel::report(error);
    }
}

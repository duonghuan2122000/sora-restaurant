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

/// RT-04: lượt gọi mới chờ xác nhận — màn nhân viên chi nhánh `branch_id` tải lại danh sách chờ.
/// Phát ngay (không qua queue) để trễ dưới 2 giây (`docs/yeu-cau-phi-chuc-nang.md` mục 1.4).
#[derive(Event, Serialize)]
#[event(broadcast(name = "order.batch.created", private = "branch.{branch_id}.service", immediately))]
pub struct OrderBatchCreated {
    pub batch_id: i64,
    pub session_id: i64,
    pub table_name: String,
    pub source: String,
    pub(crate) branch_id: i64,
}

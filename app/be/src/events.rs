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

/// RT-06: trạng thái một món vừa đổi → kênh công khai `session.{token}` của phiên bàn.
/// `session_token` chỉ dùng đặt tên kênh, không nằm trong payload (derive bỏ qua field không `pub`).
#[derive(Event, Serialize)]
#[event(broadcast(public = "session.{session_token}", immediately))]
pub struct OrderItemStatusChanged {
    pub item_id: i64,
    pub batch_id: i64,
    pub status: String,
    pub cancel_reason: Option<String>,
    #[serde(skip)]
    pub(crate) session_token: String,
}

impl OrderItemStatusChanged {
    pub fn new(
        session_token: String,
        item_id: i64,
        batch_id: i64,
        status: &str,
        cancel_reason: Option<String>,
    ) -> Self {
        Self {
            item_id,
            batch_id,
            status: status.to_string(),
            cancel_reason,
            session_token,
        }
    }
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

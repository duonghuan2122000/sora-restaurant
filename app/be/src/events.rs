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

/// RT-07: phiên bàn vừa đóng (nhân viên đóng hoặc tự đóng BR-11) → khách đang mở trang thấy "Cảm ơn quý khách".
#[derive(Event, Serialize)]
#[event(broadcast(public = "session.{session_token}", immediately))]
pub struct TableSessionClosed {
    #[serde(skip)]
    pub(crate) session_token: String,
}

/// RT-07: phiên bàn vừa chuyển sang bàn khác → khách đang mở trang đổi theo bàn mới.
#[derive(Event, Serialize)]
#[event(broadcast(public = "session.{session_token}", immediately))]
pub struct TableSessionMoved {
    pub from_table_id: i64,
    pub table_id: i64,
    pub table_name: String,
    #[serde(skip)]
    pub(crate) session_token: String,
}

/// Phát sự kiện đóng bàn; lỗi phát chỉ báo cáo, không làm hỏng thao tác đã lưu.
pub async fn notify_session_closed(session_token: String) {
    if let Err(error) = (TableSessionClosed { session_token }).dispatch().await {
        laravel::report(error);
    }
}

/// RT-08: menu chi nhánh vừa đổi (hết món, đổi giá...) → khách đang xem tải lại menu (BR-01).
/// Không kèm dữ liệu món: menu hiệu lực luôn lấy từ API.
#[derive(Event, Serialize)]
#[event(broadcast(public = "branch.{branch_id}.menu", immediately))]
pub struct MenuChanged {
    pub branch_id: i64,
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

/// RT-11: khách gọi nhân viên → màn nhân viên chi nhánh tải lại yêu cầu (và sơ đồ bàn), kêu âm thanh.
#[derive(Event, Serialize)]
#[event(broadcast(
    name = "service.request.created",
    private = "branch.{branch_id}.service",
    immediately
))]
pub struct ServiceRequestCreated {
    pub request_id: i64,
    pub(crate) branch_id: i64,
}

/// RT-11: bếp báo Sẵn sàng (hoặc hoàn tác) → màn "Chờ bưng" tải lại danh sách.
/// Không kèm dữ liệu món: danh sách luôn lấy từ API.
#[derive(Event, Serialize)]
#[event(broadcast(name = "order.ready.changed", private = "branch.{branch_id}.service", immediately))]
pub struct ReadyItemsChanged {
    pub(crate) branch_id: i64,
}

/// P-08: món riêng vừa được gửi duyệt → kênh cá nhân `user.{id}` của từng Owner.
#[derive(Event, Serialize)]
#[event(broadcast(name = "own-item.pending", private = "user.{user_id}", immediately))]
pub struct OwnItemPending {
    pub item_id: i64,
    pub item_name: String,
    pub branch_id: i64,
    #[serde(skip)]
    pub(crate) user_id: i64,
}

/// P-08: món riêng vừa được duyệt/từ chối → kênh cá nhân `user.{id}` của người đã gửi duyệt.
#[derive(Event, Serialize)]
#[event(broadcast(name = "own-item.decided", private = "user.{user_id}", immediately))]
pub struct OwnItemDecided {
    pub item_id: i64,
    pub item_name: String,
    /// "approved" hoặc "rejected".
    pub status: String,
    pub reject_reason: Option<String>,
    #[serde(skip)]
    pub(crate) user_id: i64,
}

/// Phát thông báo chờ duyệt tới một Owner; lỗi phát chỉ báo cáo, không làm hỏng thao tác đã lưu.
pub async fn notify_own_item_pending(user_id: i64, item_id: i64, item_name: String, branch_id: i64) {
    if let Err(error) = (OwnItemPending {
        item_id,
        item_name,
        branch_id,
        user_id,
    })
    .dispatch()
    .await
    {
        laravel::report(error);
    }
}

/// Phát kết quả duyệt tới người đã gửi; lỗi phát chỉ báo cáo, không làm hỏng thao tác đã lưu.
pub async fn notify_own_item_decided(
    user_id: i64,
    item_id: i64,
    item_name: String,
    status: &str,
    reject_reason: Option<String>,
) {
    if let Err(error) = (OwnItemDecided {
        item_id,
        item_name,
        status: status.to_string(),
        reject_reason,
        user_id,
    })
    .dispatch()
    .await
    {
        laravel::report(error);
    }
}

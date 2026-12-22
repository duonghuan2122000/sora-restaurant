# Kế hoạch RT-11 (chế độ gọn)

- BE: `events.rs` thêm `ServiceRequestCreated` (`service.request.created`) và `ReadyItemsChanged` (`order.ready.changed`), kênh private `branch.{id}.service` (đã có ủy quyền RT-01), phát ngay.
- Phát ở `service_requests::create` (sau transaction) và `kitchen_items::move_items` (một lần mỗi thao tác); lỗi chỉ `report`.
- Payload tối thiểu: màn hình luôn tải lại từ API.
- FE: composable `useServiceChannel` (nghe kênh, đổi chi nhánh, resync) dùng ở ServiceRequestsView, ReadyItemsView, TableMapView.
- Rủi ro: BR-12 (nối lại), phân quyền kênh theo chi nhánh.

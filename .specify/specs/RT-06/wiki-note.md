# Wiki note: RT-06 — Kênh `session.{token}`: trạng thái món

- Đã làm: sự kiện `OrderItemStatusChanged` phát tức thời lên kênh công khai `session.{session_token}` sau khi commit, ở mọi chỗ đổi `order_items.status`: xác nhận lượt gọi (`pending→cooking`), bếp xong/hoàn tác (`cooking↔ready`), phục vụ (`ready→served`), hủy món bởi nhân viên/manager và khách tự hủy (`→cancelled`).
- Payload: `item_id`, `batch_id`, `status`, `cancel_reason`; `session_token` chỉ dùng đặt tên kênh, không có trong payload (field `pub(crate)` bị derive `Event` bỏ qua).
- FE `OrdersView.vue` nghe `.OrderItemStatusChanged` trên `session.{token}` (dùng `useEcho` RT-03), gọi `applyItemStatus` cập nhật món/nút Hủy/tổng tại chỗ (idempotent: món đã hủy không bị trừ tổng lần nữa), rời kênh khi unmount; thêm `<ConnectionBanner />` và `useResyncOnReconnect(load)` (BR-12).
- File chính: `app/be/src/events.rs`, `app/be/src/http/handlers/{service_batches,kitchen_items,orders}.rs`, `app/fe/src/lib/orders.ts`, `app/fe/src/views/customer/OrdersView.vue`.
- Test: `app/be/tests/session_realtime.rs` (6 ca), `app/fe/src/__tests__/orders-view.spec.ts` (3 ca mới RT-06).
- Quyết định: gửi `immediately` (không phụ thuộc queue worker, <2s theo N-03); hủy hàng loạt khi đóng bàn để RT-07; tạo lượt gọi mới của người khác cùng bàn không thuộc RT-06; xóa món trước khi xác nhận (S-03 `PATCH` qty=0) không phát sự kiện.
- Trang wiki nên cập nhật: `wiki/cong-nghe/thoi-gian-thuc.md` (kênh `session.{token}`, sự kiện `OrderItemStatusChanged`), `wiki/nghiep-vu/luong-khach-goi-mon.md` (trang "Đơn của bàn" cập nhật realtime).

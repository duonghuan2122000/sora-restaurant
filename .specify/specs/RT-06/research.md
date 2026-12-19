# Nghiên cứu kỹ thuật: RT-06

**Mã PBI**: RT-06

- **Quyết định**: Dùng một sự kiện broadcast `OrderItemStatusChanged` trong `app/be/src/events.rs` với `#[event(broadcast(public = "session.{session_token}", immediately))]`.
  - **Lý do**: Kênh `session.{token}` là kênh công khai theo `docs/yeu-cau-phi-chuc-nang.md` mục 1.4; `immediately` đạt dưới 2 giây không cần queue worker (kết luận N-03); trường `pub(crate) session_token` dùng làm placeholder tên kênh và tự bị loại khỏi payload (derive `Event` chỉ serialize field `pub`).
  - **Phương án khác đã xem xét**: Event riêng cho từng chuyển trạng thái (nhiều struct, FE phải listen nhiều tên, không thêm giá trị); đẩy qua queue (chậm, phụ thuộc worker); phát `BatchStatusChanged` riêng (không cần, FE chỉ cần từng món).
- **Quyết định**: Phát sự kiện ngay sau khi transaction commit, lấy danh sách món bị đổi trạng thái trong transaction rồi dispatch ngoài transaction.
  - **Lý do**: Tránh phát rồi rollback; lấy được `session_token` từ JOIN sẵn có với `table_sessions`.
  - **Phương án khác đã xem xét**: Dispatch trong transaction (derive có hỗ trợ chờ commit nhưng phải đổi kiểu trả về của closure; dispatch ngoài rõ ràng hơn).
- **Quyết định**: Các điểm phát sự kiện: `service_batches::{confirm, cancel, serve}`, `kitchen_items::move_items` (`ready`, `batch_ready`, `undo`), `orders::cancel_item` (khách tự hủy).
  - **Lý do**: Đây là toàn bộ chỗ đổi `order_items.status` theo thao tác từng món. Hủy hàng loạt khi đóng bàn để RT-07 (trang chuyển "Cảm ơn" qua sự kiện đóng bàn).
- **Quyết định**: FE thêm composable nhỏ `useSessionOrdersRealtime(token, onItemStatus)`? **Không** — viết trực tiếp trong `OrdersView.vue`: `useEcho()` → `echo.channel('session.' + token).listen('.OrderItemStatusChanged', ...)`, `useResyncOnReconnect(load)`, `<ConnectionBanner />`, `onUnmounted` rời kênh.
  - **Lý do**: Chỉ một màn dùng; tránh abstraction một chỗ dùng.
  - **Phương án khác đã xem xét**: Tự focus xử lý sự kiện thành module `lib/orders.ts` (`applyItemStatus`) để test riêng — chọn cách này vì logic cập nhật món + tổng có nhánh (trùng lặp, món không có), dễ test không cần Echo.
- **Quyết định**: `applyItemStatus(data, event)` cập nhật món tại chỗ: đổi `status`, `cancel_reason`; nếu món chuyển sang `cancelled` mà trước đó chưa hủy thì trừ `line_total` khỏi `total` (không bao giờ cộng lại, nên sự kiện lặp không trừ hai lần).
  - **Lý do**: Không gọi thêm HTTP mỗi sự kiện; idempotent.
- **Quyết định**: Test BE dùng `broadcast::fake()` + gọi route thật của từng thao tác để kiểm kênh và payload (theo mẫu `tests/broadcast_spike.rs`); test FE mock `@/lib/echo`/`@/composables/useEcho` theo mẫu `orders-view.spec.ts`, `useEcho.spec.ts`.

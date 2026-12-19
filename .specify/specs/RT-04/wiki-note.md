# Wiki note: RT-04 — Sự kiện lượt gọi mới → màn nhân viên

- Đã làm: khi tạo lượt gọi mới ở trạng thái chờ xác nhận (khách H-03 hoặc nhân viên thêm hộ S-15), backend phát event `order.batch.created` (phát ngay, không qua queue) lên kênh private `branch.{id}.service`; màn "Đơn chờ xác nhận" (`/admin/orders`) nghe kênh chi nhánh đang làm việc và tải lại danh sách ngay (trễ < 2 giây), không cần thao tác hay thăm dò.
- File chính:
  - `app/be/src/events.rs`: event `OrderBatchCreated` (`#[event(broadcast(name = "order.batch.created", private = "branch.{branch_id}.service", immediately))]`, payload `batch_id, session_id, table_name, source`).
  - `app/be/src/http/handlers/orders.rs`: `finish_create` (dùng chung khách/nhân viên) phát event khi `created` mới và `status == "pending"`; lỗi phát sóng chỉ `laravel::report`, không làm hỏng việc gửi đơn.
  - `app/fe/src/views/admin/PendingBatchesView.vue`: `useEcho()` nghe `branch.${branchId}.service` / `'.order.batch.created'` → `load(true)` (tải lại không bật "Đang tải…"); `watch(branchId, immediate)` đổi/rời kênh khi đổi chi nhánh; `onBeforeUnmount` rời kênh; thêm `<ConnectionBanner />` và `useResyncOnReconnect` (RT-12).
- Quy tắc/quyết định mới:
  - Event cần đẩy ngay dùng `immediately` trong `#[event(broadcast(...))]`; tên có dấu chấm thì FE nghe bằng `.listen('.order.batch.created', ...)` (dấu `.` đầu bắt buộc).
  - Không phát event khi gửi lại trùng khóa idempotency (replay) hoặc chi nhánh `auto_confirm = true` (lượt không nằm chờ).
  - Màn nhân viên chỉ dùng event làm tín hiệu tải lại `GET /branches/{id}/order-batches/pending` (server là nguồn dữ liệu), tránh tự chèn payload gây trùng/lệch thứ tự.
  - Kênh/route thử `spike.*` (N-03/N-05) vẫn giữ, chưa dọn trong RT-04.
- Test: `app/be/tests/order_broadcast.rs` (4 test), `app/fe/src/__tests__/pending-batches-realtime.spec.ts` (5 test); mock Echo thêm vào `pending-batches.spec.ts`, `cancel-item.spec.ts`.
- Docs đã cập nhật: `docs/yeu-cau-phi-chuc-nang.md` mục 1.4 (event `order.batch.created`).
- Trang wiki nên cập nhật: `wiki/cong-nghe/thoi-gian-thuc.md`, `wiki/lo-trinh/` (trạng thái RT-04), trang màn đơn chờ xác nhận (S-02).

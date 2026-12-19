# Wiki note: RT-05 — Sự kiện đã xác nhận / hủy món → KDS

- Đã làm: backend phát sự kiện `OrderBatchConfirmed` khi xác nhận lượt gọi (kể cả đơn Tự động xác nhận mới tạo; không phát lại khi replay khóa idempotency) và `OrderItemCancelled` khi hủy món (nhân viên/quản lý hủy S-05 và khách tự hủy H-08) lên kênh private `branch.{id}.kitchen`; KDS nghe kênh bếp của chi nhánh đang chọn và tải lại danh sách ngay khi có sự kiện.
- File chính:
  - `app/be/src/events.rs`: 2 sự kiện `#[event(broadcast(private = "branch.{branch_id}.kitchen", immediately))]` + `notify_kitchen_batch_confirmed` / `notify_kitchen_item_cancelled` (lỗi phát → `laravel::report`, không làm hỏng thao tác đã lưu).
  - `app/be/src/http/handlers/service_batches.rs` (`confirm`, `cancel`), `app/be/src/http/handlers/orders.rs` (`finish_create` cho auto-confirm, `cancel_item` H-08).
  - `app/fe/src/lib/kdsCards.ts`: `KITCHEN_EVENTS`, `subscribeKitchen(echo, branchId, onChange)` (listen `.OrderBatchConfirmed`, `.OrderItemCancelled`; hủy bằng `leaveChannel('private-branch.{id}.kitchen')`).
  - `app/fe/src/views/kds/KdsBoardView.vue`: `useEcho()` + `subscribeKitchen` theo `branchId`, `<ConnectionBanner />`, `useResyncOnReconnect(() => load(true))`; giữ thăm dò 30 giây làm lưới an toàn.
  - Test: `app/be/tests/kitchen_events.rs` (7 test), `app/fe/src/__tests__/kds-realtime.spec.ts`, cập nhật `kds-board.spec.ts` mock Echo.
- Quyết định/quy tắc mới:
  - Sự kiện mang mã định danh (branch_id, batch_id, item_id); KDS tải lại toàn bộ danh sách qua API K-01 thay vì ghép delta.
  - Phát `immediately` để KDS nhận < 2 giây không phụ thuộc queue worker; lỗi phát chỉ báo cáo.
  - Không phát sự kiện nếu thao tác thất bại (403/409/422) hoặc gửi trùng idempotency.
  - Giữ kênh thử `spike.private`/`spike.denied` và route spike (test N-05/RT-01 còn dùng).
- Trang wiki nên cập nhật: `wiki/cong-nghe/thoi-gian-thuc.md` (mục kênh `branch.{id}.kitchen` đã có sự kiện thật; ghi chú tên event trần + dấu `.`), `wiki/lo-trinh/trang-thai-code.md`, `wiki/index.md` (nguồn `.specify/specs/RT-05/`).

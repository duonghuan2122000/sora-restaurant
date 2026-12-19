# Kế hoạch triển khai: RT-05 — Sự kiện đã xác nhận / hủy món → KDS

**Mã PBI**: RT-05 · Chế độ gọn (Giờ ≤ 2, spec không còn [CẦN LÀM RÕ])

## File sẽ thêm/sửa

- `app/be/src/events.rs`: thêm 2 sự kiện phát ngay (`immediately`) lên kênh private động `branch.{branch_id}.kitchen`:
  `OrderBatchConfirmed { branch_id, batch_id }` và `OrderItemCancelled { branch_id, batch_id, item_id }`;
  thêm 2 hàm `notify_kitchen_batch_confirmed` / `notify_kitchen_item_cancelled` gọi `dispatch().await`, lỗi thì `laravel::report` (không làm hỏng thao tác đã lưu).
- `app/be/src/http/handlers/service_batches.rs`: gọi `notify_kitchen_batch_confirmed(branch, id)` sau transaction `confirm`; gọi `notify_kitchen_item_cancelled(branch, batch_id, id)` sau transaction `cancel` (lấy `batch_id` từ dòng đã khóa).
- `app/be/src/http/handlers/orders.rs`: `finish_create` nhận thêm `branch_id`, phát `OrderBatchConfirmed` khi tạo mới lượt ở trạng thái `confirmed` (auto_confirm; không phát khi replay); `cancel_item` (H-08) phát `OrderItemCancelled` sau transaction (thêm `i.batch_id` vào truy vấn).
- `app/be/tests/kitchen_events.rs` (mới): test `broadcast::fake()` cho xác nhận thành công, tự động xác nhận, hủy món đang làm (quản lý), khách hủy món chờ xác nhận, xác nhận thất bại (sai trạng thái/403) không phát.
- `app/fe/src/lib/kdsCards.ts`: thêm `KITCHEN_EVENTS = ['OrderBatchConfirmed', 'OrderItemCancelled']` và `subscribeKitchen(echo, branchId, onChange)` — `echo.private('branch.{id}.kitchen')`, `channel.listen('.OrderBatchConfirmed', onChange)` (dấu `.` đầu theo N-04), `listen('.OrderItemCancelled', onChange)`, trả hàm hủy gọi `echo.leaveChannel('private-branch.{id}.kitchen')`.
- `app/fe/src/views/kds/KdsBoardView.vue`: dùng `useEcho()` (RT-03), đăng ký `subscribeKitchen` theo `branchId` (đổi chi nhánh thì rời kênh cũ, đăng ký kênh mới; rời trang thì hủy), callback gọi `load(true)`; thêm `<ConnectionBanner />` và `useResyncOnReconnect(() => void load(true))` (RT-12, BR-12). Giữ thăm dò 30 giây làm lưới an toàn + cập nhật thời gian chờ.
- `app/fe/src/__tests__/kds-realtime.spec.ts` (mới): test `subscribeKitchen` (đúng tên kênh/sự kiện, hủy rời kênh) và `KdsBoardView` nhận sự kiện gọi tải lại, đổi chi nhánh đổi kênh, rời trang rời kênh; `kds-board.spec.ts`: mock `@/lib/echo`/`useEcho` để view không mở kết nối thật.
- `.specify/specs/RT-05/evidence/`: log test BE/FE + `testcases.md`; `.specify/specs/RT-05/wiki-note.md`.

## Quyết định kỹ thuật chính

- Sự kiện `immediately` (không chờ queue worker, đáp ứng < 2 giây kể cả khi worker tắt); lỗi phát (Reverb lỗi) chỉ `report`, không trả lỗi cho người dùng vì thao tác DB đã commit — KDS vẫn có thăm dò 30 giây làm lưới an toàn.
- Sự kiện chỉ mang mã định danh; KDS tải lại toàn bộ danh sách qua API K-01 đang có (`load(true)`), không tự ghép delta — dùng chung đường đồng bộ với RT-12.
- Giữ nguyên kênh thử `spike.private`/`spike.denied` và route spike (test N-05/RT-01 còn dùng); không đụng ủy quyền kênh RT-01.
- Gửi trùng idempotency (`replayed`) không phát lại sự kiện; `staff_create` dùng chung `finish_create` nên cũng phát khi `auto_confirm`.
- Tên sự kiện trần (`OrderBatchConfirmed`, `OrderItemCancelled`), Echo phải listen với tiền tố `.` (bài học N-04).

## Điểm rủi ro / BR liên quan

- BR-09 (hủy món Đang làm chỉ Manager/Owner, bắt buộc lý do): chỉ phát sự kiện sau khi transaction hủy thành công, không phát ở nhánh lỗi 403/409/422.
- BR-12 (mất mạng): `<ConnectionBanner />` + `useResyncOnReconnect`; `useEcho` tự đóng kết nối khi rời trang.
- Thứ tự phát sự kiện với transaction: luôn gọi `notify_*` sau khi `db::transaction` trả `Ok`, tránh phát rồi rollback.
- `KdsBoardView` test hiện có mount view không mock Echo → phải mock `@/lib/echo` (hoặc `useEcho`) trong test để không tạo kết nối thật trong jsdom.

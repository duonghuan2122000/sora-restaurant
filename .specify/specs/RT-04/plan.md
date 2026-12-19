# Kế hoạch: RT-04 — Sự kiện lượt gọi mới → màn nhân viên

**Mã PBI**: RT-04 · BE+FE · 2 giờ · phụ thuộc RT-01, RT-03, S-02 · chế độ gọn (không còn [CẦN LÀM RÕ])

## File sẽ thêm/sửa

- `app/be/src/events.rs` (sửa): thêm event `OrderBatchCreated` — `#[event(broadcast(name = "order.batch.created", private = "branch.{branch_id}.service", immediately))]`; payload `batch_id, session_id, table_name, source`; `branch_id` để `pub(crate)` (chỉ dùng làm placeholder kênh).
- `app/be/src/http/handlers/orders.rs` (sửa): trong `finish_create` (dùng chung khách H-03 và nhân viên S-15), khi tạo mới và `status == "pending"` thì tra `source`/`table_name` rồi dispatch event; lỗi phát sóng thì `laravel::report` (không làm hỏng phản hồi tạo lượt). Replay/auto_confirm không phát.
- `app/be/tests/order_broadcast.rs` (mới): `broadcast::fake()` — tạo lượt chờ xác nhận → broadcast đúng kênh + payload; gửi lại trùng khóa → không phát thêm; chi nhánh `auto_confirm` → không phát.
- `app/fe/src/views/admin/PendingBatchesView.vue` (sửa): dùng `useEcho()` để nghe `branch.${branchId}.service` / `.order.batch.created` → `load(true)` (tải lại không bật "Đang tải…"); `useResyncOnReconnect(() => void load(true))`, `<ConnectionBanner />`; `watch(branchId, immediate)` vừa đổi kênh (rời kênh cũ bằng `echo.leaveChannel`) vừa tải danh sách; `onUnmounted` rời kênh.
- `app/fe/src/__tests__/pending-batches-realtime.spec.ts` (mới): mock `@/lib/echo` (channel ghi lại listener, `leaveChannel`, `state_change`) — sự kiện làm tải lại danh sách và hiện lượt mới; đổi chi nhánh rời kênh cũ/nghe kênh mới; rời trang rời kênh; `offline` hiện "Mất kết nối", nối lại thì tải lại (RT-12).
- `app/fe/src/__tests__/pending-batches.spec.ts`, `cancel-item.spec.ts` (sửa): thêm mock `@/lib/echo` (rỗng) vì view giờ gọi `useEcho()`.
- `docs/yeu-cau-phi-chuc-nang.md` (sửa mục 1.4): ghi event `order.batch.created` trên `branch.{id}.service` (RT-04).
- `.specify/specs/RT-04/evidence/`, `testcase.md`, `wiki-note.md`.

## Quyết định kỹ thuật chính

- Phát ngay (`immediately`) theo docs mục 1.4 để trễ < 2 giây, không phụ thuộc nhịp queue worker; kênh `branch.{id}.service` đã được RT-01 ủy quyền (SERVICE + chi nhánh).
- Màn nhân viên không tự chèn payload mà gọi lại `GET /branches/{id}/order-batches/pending` — đúng thứ tự, đủ dữ liệu, tránh trùng và tự khớp khi sự kiện đến vài lượt liền nhau.
- Chỉ phát cho lượt `pending`; replay (BR-03) và `auto_confirm` không phát — quan sát ở `finish_create` dùng chung 2 luồng tạo lượt.
- `watch(branchId, ..., { immediate: true })` thay cho `onMounted` + `watch` cũ để một chỗ lo cả kênh lẫn tải danh sách (không gọi 2 lần).
- Giữ nguyên kênh/route thử `spike.*` (N-03/N-05) — dọn ngoài phạm vi.

## Điểm rủi ro / BR liên quan

- BR-12: mất kết nối hiện banner (RT-03) và tự đồng bộ lại khi nối lại (RT-12) — dùng lại composable, không tự viết.
- BR-03: gửi lại trùng khóa là `replay`, không được phát thông báo "lượt mới".
- Quyền nghe kênh: chỉ người được giao chi nhánh (RT-01); FE chỉ nghe đúng `branchId` đang làm việc.
- Echo cần `.listen('.order.batch.created', ...)` có dấu `.` đầu (tên có dấu chấm) — thiếu dấu sẽ không nhận gì (N-04).
- Lỗi Reverb/queue không được làm khách gửi đơn thất bại.

# Danh sách Task: RT-05 — Sự kiện đã xác nhận / hủy món → KDS

**Mã PBI**: RT-05
**Nguồn**: plan.md, spec.md

## Pha 1: Setup

- [X] T001 Chuẩn bị môi trường test BE (`cp app/be/.env.testing.example app/be/.env.testing`) và FE (`npm install` trong `app/fe` nếu chưa có `node_modules`).

## Pha 2: Foundational — Sự kiện backend (User Story 1 & 2)

- [X] T002 [US1] Trong `app/be/src/events.rs` thêm `OrderBatchConfirmed { branch_id, batch_id }` và `OrderItemCancelled { branch_id, batch_id, item_id }` với `#[event(broadcast(private = "branch.{branch_id}.kitchen", immediately))]`, cùng 2 hàm `notify_kitchen_batch_confirmed` / `notify_kitchen_item_cancelled` (lỗi `dispatch` → `laravel::report`).
- [X] T003 [US1] Trong `app/be/src/http/handlers/service_batches.rs`: sau transaction `confirm` gọi `notify_kitchen_batch_confirmed(branch, id)`; trong `cancel` trả kèm `batch_id` từ dòng đã khóa và sau transaction gọi `notify_kitchen_item_cancelled(branch, batch_id, id)`.
- [X] T004 [US2] Trong `app/be/src/http/handlers/orders.rs`: `finish_create` nhận `branch_id`, phát `OrderBatchConfirmed` khi tạo mới lượt `confirmed` (không phát khi `replayed`); `cancel_item` (H-08) select thêm `i.batch_id` và phát `OrderItemCancelled` sau transaction.
- [X] T005 [US1] Viết `app/be/tests/kitchen_events.rs`: xác nhận thành công phát `OrderBatchConfirmed` trên `private-branch.{id}.kitchen`; auto-confirm khi gửi đơn phát sự kiện; gửi lại trùng khóa không phát lại; hủy món Đang làm phát `OrderItemCancelled`; khách hủy món Chờ xác nhận phát `OrderItemCancelled`; xác nhận/hủy thất bại (403/409) không phát sự kiện.

## Pha 3: User Story 3 — KDS nghe kênh bếp và tự tải lại

- [X] T006 [US3] Trong `app/fe/src/lib/kdsCards.ts` thêm `KITCHEN_EVENTS` và `subscribeKitchen(echo, branchId, onChange)` (kênh `branch.{id}.kitchen`, listen `.OrderBatchConfirmed`/`.OrderItemCancelled`, trả hàm `leaveChannel('private-branch.{id}.kitchen')`).
- [X] T007 [US3] Trong `app/fe/src/views/kds/KdsBoardView.vue`: dùng `useEcho()` + `subscribeKitchen` theo `branchId` (đổi chi nhánh đổi kênh, rời trang rời kênh), callback `load(true)`; thêm `<ConnectionBanner />` + `useResyncOnReconnect(() => void load(true))`; giữ thăm dò 30 giây làm lưới an toàn.
- [X] T008 [US3] Viết `app/fe/src/__tests__/kds-realtime.spec.ts` (nghe đúng kênh/sự kiện, nhận sự kiện tải lại bảng, đổi chi nhánh đổi kênh, rời trang rời kênh) và cập nhật `app/fe/src/__tests__/kds-board.spec.ts` mock Echo để không mở kết nối thật.

## Pha cuối: Polish & Cross-cutting

- [X] T009 Chạy `cargo fmt --check && cargo clippy --all-targets -- -D warnings && cargo test` trong `app/be`; ghi log tổng kết vào `.specify/specs/RT-05/evidence/testcases.md`.
- [X] T010 Chạy `npm run build`, `npx vitest run`, `npm run lint` trong `app/fe`; lưu log vào `.specify/specs/RT-05/evidence/` và bổ sung kết quả vào `testcases.md`.
- [X] T011 Viết `.specify/specs/RT-05/wiki-note.md` (≤ 25 dòng) ghi việc đã làm, file chính, quyết định và trang wiki cần cập nhật.

## Sơ đồ phụ thuộc

```text
T001 → T002 → T003 → T004 → T005 → T009
T001 → T006 → T007 → T008 → T010
T009 + T010 → T011
```

## Chiến lược triển khai

- Backend phát sự kiện (T002–T005) và frontend nghe kênh (T006–T008) độc lập với nhau sau T001; có thể làm nối tiếp BE rồi FE.
- MVP: luồng xác nhận → KDS hiện thẻ mới (T002, T003, T006, T007).

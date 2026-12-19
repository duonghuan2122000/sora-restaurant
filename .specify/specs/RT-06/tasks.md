# Danh sách Task: Kênh `session.{token}` — trạng thái món

**Mã PBI**: RT-06
**Nguồn**: plan.md, spec.md, research.md

## Pha 1: Setup

- [X] T001 Thêm sự kiện `OrderItemStatusChanged` (`item_id`, `batch_id`, `status`, `cancel_reason`, `pub(crate) session_token`) phát `public = "session.{session_token}"` tức thời tại `app/be/src/events.rs`

## Pha 2: Foundational

- [X] T002 [P] [US1] Phát sự kiện khi nhân viên xác nhận lượt gọi (`service_batches::confirm`), hủy món (`service_batches::cancel`), đánh dấu phục vụ (`service_batches::serve`) tại `app/be/src/http/handlers/service_batches.rs`

## Pha 3: User Story 1 — Trạng thái món cập nhật ngay trên trang "Đơn của bàn" (Ưu tiên: P1) 🎯 MVP

**Mục tiêu**: Mọi chuyển trạng thái món đều phát sự kiện lên `session.{token}`; trang "Đơn của bàn" cập nhật ngay trạng thái, nút Hủy, tổng; mất kết nối có banner và tự đồng bộ lại.
**Tiêu chí kiểm thử độc lập**: Test BE bằng `broadcast::fake()` xác nhận đúng kênh/payload cho từng chuyển trạng thái; test FE mount `OrdersView` với Echo giả xác nhận cập nhật món, tổng và rời kênh.

- [X] T003 [P] [US1] Phát sự kiện khi bếp đổi trạng thái (`ready`, `batch_ready`, `undo`) trong `kitchen_items::move_items` tại `app/be/src/http/handlers/kitchen_items.rs`
- [X] T004 [P] [US1] Phát sự kiện khi khách tự hủy món Chờ xác nhận tại `app/be/src/http/handlers/orders.rs`
- [X] T005 [P] [US1] Thêm `applyItemStatus` (cập nhật món, trừ tổng idempotent, bỏ qua món lạ) và kiểu payload trong `app/fe/src/lib/orders.ts`
- [X] T006 [US1] Gắn Echo + kênh `session.{token}` + `<ConnectionBanner />` + `useResyncOnReconnect(load)` vào `app/fe/src/views/customer/OrdersView.vue`, rời kênh khi unmount
- [X] T007 [P] [US1] Viết test BE `app/be/tests/session_realtime.rs`: phát đúng kênh `session.{token}`/payload cho xác nhận, sẵn sàng, hoàn tác, phục vụ, hủy (nhân viên + khách), không phát khi thao tác lỗi
- [X] T008 [P] [US1] Viết test FE trong `app/fe/src/__tests__/orders-view.spec.ts`: cập nhật trạng thái/tổng/nút Hủy theo sự kiện, bỏ qua món lạ/sự kiện trùng, rời kênh khi unmount, banner + tải lại khi nối lại

## Pha cuối: Polish & Cross-cutting

- [X] T009 Chạy `cargo fmt --check`, `cargo clippy --all-targets -- -D warnings`, `cargo test` tại `app/be` và `npm run build`, `npm run test:unit`, `npm run lint` tại `app/fe`; lưu log vào `.specify/specs/RT-06/evidence/` và viết `testcase.md`
- [X] T010 Ghi `.specify/specs/RT-06/wiki-note.md`

## Sơ đồ phụ thuộc

```text
T001 → T002 → T003/T004 → T007
T005 → T006 → T008
T007 + T008 → T009 → T010
```

## Chiến lược triển khai

- MVP: User Story 1 (toàn bộ hạng mục).
- BE và FE làm song song sau T001/T005; gộp kiểm tra cuối ở T009.

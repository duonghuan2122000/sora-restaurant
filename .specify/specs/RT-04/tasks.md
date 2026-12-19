# Danh sách Task: RT-04

**Mã PBI**: RT-04

- [X] T001 [BE] Thêm event `OrderBatchCreated` (`order.batch.created`, kênh private `branch.{branch_id}.service`, `immediately`) trong `app/be/src/events.rs`
- [X] T002 [BE] Phát event trong `finish_create` của `app/be/src/http/handlers/orders.rs` khi tạo mới lượt `pending` (không phát khi replay/`auto_confirm`; lỗi phát sóng chỉ `laravel::report`)
- [X] T003 [BE] Viết test `app/be/tests/order_broadcast.rs` (phát đúng kênh + payload; replay không phát; `auto_confirm` không phát)
- [X] T004 [BE] Chạy `cargo fmt --check`, `cargo clippy --all-targets -- -D warnings`, `cargo test`, lưu log vào `.specify/specs/RT-04/evidence/be-*.log`
- [X] T005 [FE] Nghe kênh `branch.{id}.service` sự kiện `.order.batch.created` trong `app/fe/src/views/admin/PendingBatchesView.vue`: tải lại danh sách, đổi/rời kênh theo chi nhánh và khi rời trang, thêm `ConnectionBanner` + `useResyncOnReconnect`
- [X] T006 [FE] Thêm mock `@/lib/echo` cho `pending-batches.spec.ts`, `cancel-item.spec.ts`; viết test mới `app/fe/src/__tests__/pending-batches-realtime.spec.ts`
- [X] T007 [FE] Chạy `npm run test:unit`, `npm run build`, `npm run lint`, lưu log vào `.specify/specs/RT-04/evidence/fe-*.log`
- [X] T008 [Docs] Ghi event `order.batch.created` vào `docs/yeu-cau-phi-chuc-nang.md` mục 1.4
- [X] T009 Viết `.specify/specs/RT-04/evidence/testcases.md` và ảnh/chụp kết quả test (nếu có)
- [X] T010 Ghi `.specify/specs/RT-04/wiki-note.md`

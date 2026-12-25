# Tasks: T-04

- [x] T001 Thêm test `hai_nhan_vien_huy_dong_thoi_cung_mon_chi_mot_thanh_cong` vào `app/be/tests/service_batches.rs`: 2 request hủy đồng thời cùng `order_item_id` qua `tokio::join!`, assert đúng 1 response 200 và 1 response 409 `item_not_cancellable`.
- [x] T002 Trong cùng test, assert sau cùng `order_items.status = 'cancelled'` và `COUNT(*) audit_logs (action='order_item.cancel', entity_id=item)` = 1.
- [x] T003 Chạy `cargo fmt --check`, `cargo clippy --all-targets -- -D warnings`, `cargo test` — toàn bộ qua.
- [x] T004 Chụp bằng chứng: lưu log `cargo test` vào `.specify/specs/T-04/evidence/cargo-test.log`.

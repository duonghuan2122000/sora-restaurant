# Tasks: Q-01 — Lịch sử đổi giá món

- [x] T001 Migration `price_history` tại `app/be/database/migrations/2026_12_07_000060_create_price_history_table.rs`
- [x] T002 Hàm `record_price_change` trong `app/be/src/services/menu_items.rs`
- [x] T003 Gọi `record_price_change` trong `app/be/src/http/handlers/menu_items.rs` (update, giá chung)
- [x] T004 Gọi `record_price_change` trong `app/be/src/http/handlers/branch_item_prices.rs` (update + destroy, giá riêng)
- [x] T005 [P] Test `app/be/tests/price_history.rs`: đổi giá chung tạo bản ghi, đổi giá riêng tạo bản ghi, không đổi giá không tạo bản ghi, trở về giá chung tạo bản ghi
- [x] T006 Chạy `cargo fmt --check && cargo clippy --all-targets && cargo test`, lưu log tóm tắt vào `.specify/specs/Q-01/evidence/`

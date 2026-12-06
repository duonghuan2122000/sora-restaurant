# Danh sách tác vụ: E-03

**Mã PBI**: E-03

- [x] T001 Migration thêm `price` trong `app/be/database/migrations/2026_12_06_000051_alter_branch_item_overrides_add_price.rs`
- [x] T002 Handler index/update/destroy trong `app/be/src/http/handlers/branch_item_prices.rs`, khai báo ở `mod.rs`
- [x] T003 Route trong `app/be/src/routes/web.rs`
- [x] T004 Test trong `app/be/tests/branch_item_prices.rs` (đặt, trở về giá chung, 422/404/403, audit)
- [x] T005 Chạy `cargo fmt --check`, `cargo clippy`, `cargo test`; log trong `.specify/specs/E-03/evidence/`

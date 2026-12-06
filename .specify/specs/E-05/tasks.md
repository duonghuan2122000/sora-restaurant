# Danh sách tác vụ: E-05

**Mã PBI**: E-05

- [x] T001 Migration thêm `sold_out` trong `app/be/database/migrations/2026_12_06_000050_alter_branch_item_overrides_add_sold_out.rs`
- [x] T002 Handler index/update trong `app/be/src/http/handlers/branch_item_sold_out.rs`, khai báo ở `mod.rs`
- [x] T003 Route trong `app/be/src/routes/web.rs`
- [x] T004 Test trong `app/be/tests/branch_item_sold_out.rs` (staff, kitchen, tách chi nhánh, 422/404/403)
- [x] T005 Chạy `cargo fmt --check`, `cargo clippy`, `cargo test`; log trong `.specify/specs/E-05/evidence/` (fmt, clippy chạy bằng toolchain stable do 1.99 thiếu binary; test toàn bộ qua)

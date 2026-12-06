# Danh sách tác vụ: H-01 — Lưu lượt gọi món và từng món

**Mã PBI**: H-01

- [x] T001 Viết migration `order_batches` trong `app/be/database/migrations/2026_12_06_000040_create_order_batches_table.rs`
- [x] T002 Viết migration `order_items` trong `app/be/database/migrations/2026_12_06_000041_create_order_items_table.rs`
- [x] T003 Tạo model `OrderBatch` trong `app/be/src/models/order_batch.rs`
- [x] T004 Tạo model `OrderItem` trong `app/be/src/models/order_item.rs`
- [x] T005 Khai báo và re-export model trong `app/be/src/models/mod.rs`
- [x] T006 Viết test cột, mặc định và khóa gửi unique trong `app/be/tests/order_batches.rs`
- [x] T007 Chạy `cargo fmt --check`, `cargo clippy --all-targets -- -D warnings`, `cargo test`; ghi log vào `.specify/specs/H-01/evidence/`

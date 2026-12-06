# Danh sách tác vụ: H-06

**Mã PBI**: H-06

- [x] T001 Tạo handler `list` trong `app/be/src/http/handlers/orders.rs` và khai báo ở `app/be/src/http/handlers/mod.rs`
- [x] T002 Đăng ký route GET `/customer/sessions/{token}/orders` trong `app/be/src/routes/api/orders.rs`
- [x] T003 Viết test (nhiều lượt, món hủy không tính total, cách ly phiên, 404, phiên rỗng) trong `app/be/tests/session_orders.rs`
- [x] T004 Chạy `cargo fmt --check`, `cargo clippy --all-targets -- -D warnings`, `cargo test`; ghi log vào `.specify/specs/H-06/evidence/`

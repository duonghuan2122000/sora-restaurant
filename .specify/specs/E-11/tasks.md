# Danh sách tác vụ: E-11

**Mã PBI**: E-11

- [x] T001 Service cache `app/be/src/services/menu_cache.rs`
- [x] T002 Handler `app/be/src/http/handlers/customer_menu.rs` + route `app/be/src/routes/api/customer.rs`
- [x] T003 Middleware `app/be/src/http/middleware/menu_cache.rs` gắn vào `app/be/src/routes/web.rs`
- [x] T004 Test `app/be/tests/customer_menu.rs` (cache, xóa cache khi đổi giá, 404)
- [x] T005 fmt + clippy qua; test qua với cache store `memory` (log `evidence/test.log` (đã dọn))

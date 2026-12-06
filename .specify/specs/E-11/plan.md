# Kế hoạch: E-11

- `services/menu_cache.rs`: `for_branch` (cache::remember, khóa `menu:{version}:{branch}`, TTL 1 giờ), `bump()` tăng `menu:version`.
- `http/handlers/customer_menu.rs` + route trong `routes/api/customer.rs`.
- `http/middleware/menu_cache.rs` (`bump_menu_cache`): sau request ghi thành công thì bump; gắn vào nhóm route menu chung (Owner), nhóm chi nhánh (ghi đè/giá/khu vực/bàn), nhóm sold-out trong `routes/web.rs`.
- Quyết định: version chung thay vì xóa từng khóa (chi nhánh khác cũng bị xóa; chấp nhận). Nhóm route chi nhánh còn gồm khu vực/bàn nên bump thừa, vô hại.
- Test `tests/customer_menu.rs`.

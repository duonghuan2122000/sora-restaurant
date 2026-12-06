# Kế hoạch: E-10

- Thêm `app/be/src/services/effective_menu.rs` (`for_branch(branch_id)`), 1 truy vấn SQL JOIN categories + LEFT JOIN branch_item_overrides.
- Test `app/be/tests/effective_menu.rs`.
- Quyết định: là hàm service, chưa có endpoint (F/H sẽ dùng); khung giờ để tầng khách lọc.

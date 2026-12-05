# Ghi chú wiki D-03

- Đã làm: migration `tables`, API CRUD bàn `/branches/{branch}/tables`, token QR ngẫu nhiên 24 ký tự (`laravel::str::random`), nối `count_tables` của D-01.
- File chính: app/be/database/migrations/2026_12_05_000020_create_tables_table.rs, src/services/tables.rs, src/http/handlers/tables.rs, src/routes/web.rs, tests/tables.rs.
- Quyết định: khu vực bắt buộc; tên ≤ 30 ký tự, unique theo chi nhánh (name_key); ghế 1–100 mặc định 4; xóa bàn xóa cứng; token không sửa được qua PUT (đổi QR ở D-06); route đặt ở web.rs cùng areas.
- Test BE cần MariaDB + .env.testing (APP_KEY thật); `cargo fmt`/`clippy` qua rustup hỏng trong sandbox, đã dùng rustfmt trực tiếp (--edition 2024).
- Trang wiki nên cập nhật: nghiệp vụ bàn & QR, schema `tables`, lộ trình (D-03 xong).

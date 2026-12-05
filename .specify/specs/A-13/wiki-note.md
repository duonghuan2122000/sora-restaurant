# Wiki note A-13

- Bộ đếm khóa đăng nhập sai chuyển sang cache store `database` (bảng `cache`, `cache_locks`); `.env.example` và test dùng `CACHE_STORE=database`.
- File chính: app/be/database/migrations/2026_12_05_000011_create_cache_table.rs, app/be/src/testing.rs, app/be/tests/auth_throttle.rs.
- Ngưỡng 5/20 trong 15 phút giữ nguyên, chủ dự án đã xác nhận giữ nguyên.
- Mẹo: thêm migration mới cần touch src/app.rs để macro migrations! build lại.
- Wiki nên cập nhật: trang xác thực/đăng nhập và công nghệ BE (cache store), lộ trình A-13.

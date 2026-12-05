# Kế hoạch triển khai: N-06

- Bật `.refresh_database()` trong `app/be/src/testing.rs` (đọc `DATABASE_URL` từ `.env.testing`/`.env`).
- Thêm `app/be/.env.testing.example` (DB riêng `sora_restaurant_test`); `.env.testing` đã bị bỏ qua khỏi repo.
- Thêm `app/be/tests/database.rs`: smoke test `SELECT 1`.
- Cập nhật `app/be/CLAUDE.md` (hướng dẫn tạo DB test, quyền tạo DB), `app/be/README.md`.
- CI hiện đã có service MySQL và `DATABASE_URL`, giữ nguyên.

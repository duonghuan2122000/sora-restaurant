# Kế hoạch A-13

- Thêm `app/be/database/migrations/2026_12_05_000011_create_cache_table.rs` (`laravel::cache::tables!()` tạo `cache`, `cache_locks`).
- `app/be/.env.example` và `app/be/src/testing.rs`: `CACHE_STORE=database`.
- Test: `app/be/tests/auth_throttle.rs` chạy trên store database; thêm test xác nhận bộ đếm nằm trong bảng `cache`.
- Docs: `docs/yeu-cau-phi-chuc-nang.md` ghi ngưỡng, kho dùng chung và cần chủ dự án xác nhận.
- Rủi ro: cache database ghi trong transaction thì rollback theo; login không dùng transaction nên không ảnh hưởng. Macro `migrations!` cần build lại (touch `src/app.rs`) để nhận migration mới.

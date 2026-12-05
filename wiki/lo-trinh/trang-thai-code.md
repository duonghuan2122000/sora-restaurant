---
title: Trạng thái code hiện tại
date: 2026-12-05
tags: [trang-thai, code, scaffold]
sources: [app/be, app/fe]
---

# Trạng thái code hiện tại

Page này đổi nhanh nhất trong wiki — cập nhật mỗi khi ingest tiến triển code mới (migration, endpoint, component). Đối chiếu với [[lo-trinh-trien-khai]].

## Backend (`app/be`) — tại 2026-12-05

Mới ở dạng **scaffold trần**, chưa có hạng mục nghiệp vụ nào:

```
app/be/
  Cargo.toml              laravel-rust =0.1.6, features database-mysql/s3/reverb
  rust-toolchain.toml     Rust 1.99
  build.rs                theo dõi database/migrations/
  src/
    main.rs, lib.rs, app.rs   configure(): with_migrations + with_routing (api + channels)
    config/
      cors.rs, database.rs, mod.rs
    http/
      handlers/health.rs      duy nhất 1 handler: GET /health
      handlers/mod.rs, middleware/mod.rs (rỗng), mod.rs
    routes/
      api.rs                  /health + gọi routes() của 14 module làn (N-07)
      api/                    accounts, brand, menu, tables, overrides, customer, orders,
                              service, kds, calls, realtime, reports, pricing, approvals — đều RỖNG
      channels.rs             fn routes(_channel: &mut Channels) {}  — RỖNG, chưa ủy quyền kênh nào
      mod.rs
    testing.rs
  database/migrations/.gitkeep   CHƯA CÓ MIGRATION NÀO
  tests/api.rs
```

- Không có bảng nào trong [[mo-hinh-du-lieu]] đã thành migration thật.
- `.refresh_database()` trong `src/testing.rs` đã bật (N-06): test chạy trên MySQL, mỗi test một DB sạch; cấu hình qua `.env.testing` (mẫu `.env.testing.example`), smoke test `tests/database.rs`.
- Tương ứng: N-06 xong; N-07…N-11 (Đợt 0) chưa làm.

## Frontend (`app/fe`) — tại 2026-12-05

Scaffold `create-vue` + shadcn-vue mặc định, mới thêm 1 component UI:

```
app/fe/
  components.json          style new-york, màu neutral, icon lucide
  src/
    App.vue, main.ts
    router/index.ts         chưa tách theo bề mặt (khách/admin/kds) — N-15 chưa làm
    lib/
      api.ts                 gọi backend qua VITE_API_URL
      echo.ts                 Laravel Echo + pusher-js, broadcaster reverb
      utils.ts
    components/ui/button/    DUY NHẤT 1 component shadcn-vue đã thêm: Button
    views/HomeView.vue       view mặc định của create-vue, chưa phải màn nghiệp vụ
    __tests__/utils.spec.ts
```

- Chưa có layout khách/quản trị/KDS (N-16, N-17, N-18).
- Chưa có type nào trong `src/types/` (quy ước lộ trình: mỗi làn 1 file type, vd `menu.ts`, `order.ts`).
- Chưa có store Pinia nghiệp vụ nào.

## Đối chiếu lộ trình
N-01 (spike xác thực cookie session) đã xong. Code mới: BE có bảng `users` tối thiểu (migration `2026_12_05_000001_create_users_table`), model `User` (`src/models/user.rs`), session guard trong `src/app.rs`, `src/routes/web.rs` + `src/http/handlers/auth.rs` (`/auth/csrf`, `/auth/login`, `/auth/me`, `/auth/logout`), CORS thêm `auth/*`, `tests/auth.rs` (4 test), `refresh_database` bật trong `testing.rs`; FE có `lib/api.ts` (`web()`, XSRF), `stores/auth.ts`, `views/AuthSpikeView.vue` (route `/spike/auth`), `__tests__/auth.spec.ts`. Bảng `users` sẽ được N-09 mở rộng. Việc kế tiếp: N-02…N-05 và migration N-06…N-11.

## Liên quan
[[lo-trinh-trien-khai]] · [[kien-truc-cong-nghe]] · [[mo-hinh-du-lieu]] · [[thoi-gian-thuc]] (channels.rs rỗng)

# Chạy thử nhanh: A-05

```sh
cd app/be
cargo run -- migrate:fresh --seed   # sora-q1, sora-q3; staff@sora.test được giao sora-q1
cargo run
```

1. `GET /auth/csrf`, rồi `POST /auth/login` `{"login":"staff@sora.test","password":"password"}` (kèm X-XSRF-TOKEN).
2. `GET /auth/branches/<id sora-q1>` → 200 `{id, code, name, station}`.
3. `GET /auth/branches/<id sora-q3>` → 403 `{"code":"forbidden","message":"Bạn không được giao chi nhánh này."}`.
4. Đăng nhập `owner@sora.test` → cả hai 200; `GET /auth/branches/999999` → 404.

Kiểm tự động: `cargo test --test branches_access`.

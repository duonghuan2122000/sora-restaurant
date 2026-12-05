# Quickstart: D-01

```sh
cd app/be
cargo run -- migrate:fresh --seed
cargo test --test areas
```

Thử tay (đăng nhập `manager@sora.test` qua `/auth/login`, lấy id chi nhánh từ `GET /branches`):
1. `POST /branches/{id}/areas {"name":"Tầng 1"}` → 201, `sort` 1.
2. `POST /branches/{id}/areas {"name":"Sân vườn"}` → `sort` 2.
3. `POST /branches/{id}/areas/reorder {"ids":[2,1]}` → danh sách đảo thứ tự.
4. `POST` lại `{"name":"tầng 1"}` → 422.
5. Dùng tài khoản chi nhánh khác → 403.

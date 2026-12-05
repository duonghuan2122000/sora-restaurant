# Chạy thử nhanh: A-07

```sh
cd app/be
cargo run -- migrate:fresh --seed
cargo run
```

1. `GET /auth/csrf`, đăng nhập `owner@sora.test` / `password`.
2. `GET /users` → thấy manager, staff, kitchen mẫu.
3. `POST /users` `{"name":"Lan","email":"lan@sora.test","password":"matkhau123","role":"staff","branches":[<id sora-q1>]}` → 201.
4. `PATCH /users/<id>` `{"name":"Lan B"}` → 200.
5. Đăng nhập `manager@sora.test`: `GET /users` chỉ thấy người cùng chi nhánh; tạo role `manager` → 403.

Kiểm tự động: `cargo test --test staff_accounts`.

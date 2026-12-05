# Chạy thử C-01

```sh
cd app/be
cargo run -- migrate:fresh --seed
cargo run
# đăng nhập owner@sora.test / password (GET /auth/csrf, POST /auth/login), rồi:
# POST /menu/categories {"name":"Bữa sáng","time_from":"06:00","time_to":"10:00"}
# GET /menu/categories ; PUT /menu/categories/1 {"visible":false} ; DELETE /menu/categories/1
cargo test --test categories
```

# Quickstart N-11

```sh
cd app/be
cargo run -- migrate:fresh --seed   # tạo lại cấu trúc + nạp mẫu
cargo run -- db:seed                # chạy lại: không tạo trùng
cargo test --test seeders
```

Kiểm tra: 1 brand_settings, 2 branches, 4 users, 4 user_branches; mật khẩu mẫu `password` cho cả 4 tài khoản (chỉ dev/test).

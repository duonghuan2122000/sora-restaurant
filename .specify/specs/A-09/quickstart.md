# Chạy thử A-09

1. `cd app/be && cargo run -- migrate:fresh --seed && cargo run`
2. Lấy CSRF (`GET /api/auth/csrf`), đăng nhập `owner@sora.test` / `password`.
3. `POST /api/users/{id}/deactivate` với id của `staff@sora.test` → `active=false`; đăng nhập staff bị từ chối.
4. `POST /api/users/{id}/activate` → đăng nhập lại được.
5. `POST /api/users/{id}/password` `{"password":"matkhau-moi-1"}` → đăng nhập bằng mật khẩu mới, mật khẩu `password` bị từ chối.
6. Kiểm `audit_logs` có `user.deactivate`, `user.activate`, `user.reset_password`.
7. Tự động: `cargo test --test staff_status`.

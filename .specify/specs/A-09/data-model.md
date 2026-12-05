# Mô hình dữ liệu: A-09

Không đổi cấu trúc. Dùng sẵn:

- `users.active` (bool): khóa = false, mở = true.
- `users.password` (băm), `users.remember_token`.
- `audit_logs`: hành động `user.deactivate`, `user.activate`, `user.reset_password`; `entity = user`, `entity_id` = id nhân viên; `before`/`after` = `{ "active": bool }` (đặt lại mật khẩu: không có giá trị mật khẩu).

Quy tắc: không tác động tài khoản `owner`; không tự khóa chính mình.

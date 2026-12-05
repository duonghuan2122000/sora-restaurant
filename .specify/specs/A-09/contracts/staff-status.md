# Hợp đồng API: khóa/mở tài khoản, đặt lại mật khẩu

Cần session đăng nhập; vai trò owner hoặc manager. Thành công trả `StaffAccount` như A-07 (không có mật khẩu).

| Method | Đường dẫn | Body | Kết quả |
|---|---|---|---|
| POST | `/api/users/{user}/deactivate` | — | 200, `active=false` |
| POST | `/api/users/{user}/activate` | — | 200, `active=true` |
| POST | `/api/users/{user}/password` | `{ "password": "..." }` (>= 8 ký tự) | 200 |

Lỗi: 401 `unauthenticated`; 403 `forbidden` (staff/kitchen, Manager ngoài phạm vi hoặc mục tiêu manager/owner, tự khóa mình, mục tiêu owner); 404 `not_found` (Owner, id không tồn tại); 422 `validation_failed` (mật khẩu thiếu/ngắn).

Thao tác khóa/mở idempotent. Đặt lại mật khẩu cho tài khoản đang khóa được phép và không đổi `active`.

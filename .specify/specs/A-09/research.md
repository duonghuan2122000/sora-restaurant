# Nghiên cứu: A-09

## Khóa tài khoản và phiên đang đăng nhập

- **Quyết định**: đặt `users.active = false`; dựa vào `Accounts::find` (lọc `active = true`) để mọi yêu cầu kế tiếp của người đó bị đăng xuất.
- **Lý do**: đã có sẵn từ A-06, không cần bảng phiên.
- **Khác**: xóa phiên trong bảng sessions (phụ thuộc driver, không cần).

## Đặt lại mật khẩu

- **Quyết định**: mật khẩu do người thao tác nhập (`password` rule, tối thiểu 8), băm bằng kiểu `Password`/`PasswordHash` như A-07; đồng thời xoay `remember_token`.
- **Lý do**: chưa có kênh gửi email/SMS; sinh mật khẩu ngẫu nhiên phải trả cho người gọi, khó an toàn hơn.
- **Khác**: sinh mật khẩu tạm; link đặt lại qua email (ngoài phạm vi).

## Route và quyền

- **Quyết định**: `POST` hành động riêng dưới `/users/{user}/...` trong nhóm `require_roles(MANAGEMENT)`.
- **Lý do**: tách khỏi `PATCH /users/{user}` (A-07 FR-010 không đổi trạng thái/mật khẩu).

## Trả về

- **Quyết định**: khóa/mở trả `StaffAccount`; đặt lại mật khẩu trả `StaffAccount` (200).

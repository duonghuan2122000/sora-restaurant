# Nghiên cứu: A-07 — Danh sách / tạo / sửa nhân viên

## 1. Phạm vi nhìn thấy của Manager

- **Quyết định**: dùng `branch_scope(&user)` (A-05). Manager: lấy id người được giao ít nhất một chi nhánh trong phạm vi, loại vai trò owner; Owner: không giới hạn.
- **Lý do**: dùng lại cơ chế chung; không lưu tạm nên gỡ giao có hiệu lực ngay.
- **Phương án khác**: thêm cột chi nhánh chính cho user — vượt phạm vi, phải migration.

## 2. Tạo/sửa bởi Manager

- **Quyết định**: Manager chỉ tạo staff/kitchen vào chi nhánh trong phạm vi; sửa được người trong phạm vi (không phải owner), không đổi vai trò; chi nhánh ngoài phạm vi của người được sửa giữ nguyên.
- **Lý do**: tránh leo quyền khi A-08 chưa làm; chỉ là giới hạn tối thiểu.
- **Phương án khác**: Owner-only cho tạo/sửa đến A-08 — an toàn nhưng chặn luồng Manager sớm và A-08 phải mở lại route.

## 3. Mật khẩu và định danh đăng nhập

- **Quyết định**: tạo bằng `create!(User {..})` với `password` dạng text (framework băm, như test hiện có); email chữ thường, phone bỏ khoảng trắng để khớp `find_for_login`.
- **Lý do**: đăng nhập tra cứu `login` đã được chuẩn hóa chữ thường/bỏ khoảng trắng.

## 4. Sửa một phần

- **Quyết định**: `PATCH /users/{user}` với `Sometimes<T>`; trường vắng giữ nguyên, `email`/`phone` gửi `null` để xóa (nếu vẫn còn cách đăng nhập khác).
- **Lý do**: đúng cách của framework cho cập nhật một phần.

## 5. Đổi danh sách chi nhánh

- **Quyết định**: thay thế tập (xóa dòng không còn, thêm dòng mới, giữ nguyên dòng đang có để bảo toàn `station`).
- **Lý do**: không làm mất trạm bếp đã gán (A-08).

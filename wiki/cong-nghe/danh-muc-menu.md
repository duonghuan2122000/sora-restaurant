# Danh mục menu (C-01)

Nguồn: `.specify/specs/C-01/`, `docs/nghiep-vu.md` mục 4.1, BR-08, BR-10.

- Bảng `categories`: `branch_id` (null = chung), `name`, `name_key` (chữ thường, kiểm trùng), `sort`, `visible`, `time_from`/`time_to` (chuỗi `HH:MM`), `deleted_at` (xóa mềm).
- API (nhóm web, session, chỉ Owner; vai trò khác 403, chưa đăng nhập 401): `GET/POST /menu/categories`, `GET/PUT/DELETE /menu/categories/{id}`.
- Quy tắc: tên 1-60 ký tự, không trùng danh mục chưa xóa (không phân biệt hoa thường); khung giờ đủ hai đầu hoặc không, hai đầu khác nhau, bắt đầu > kết thúc là qua nửa đêm; PUT chỉ đổi trường có mặt, `null` ở giờ là xóa khung giờ.
- Xóa mềm; còn món thì 409 `category_not_empty`. `services::categories::count_items` hiện trả 0 vì chưa có `menu_items` — C-03 phải nối thật.
- Mỗi thao tác ghi `audit_logs` (`category.create|update|delete`).
- Kéo thả thứ tự: C-13; màn FE: C-02. Liên quan: [[kiem-vai-tro]], [[menu-va-da-chi-nhanh]].

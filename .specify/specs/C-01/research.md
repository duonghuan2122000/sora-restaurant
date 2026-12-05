# Nghiên cứu C-01

## Ai được quản lý
- **Quyết định**: chỉ Owner (`require_roles(OWNER)`); mọi vai trò khác 403.
- **Lý do**: bảng quyền (`docs/nghiep-vu.md` 4.7) — menu chung do Owner quản lý.
- **Khác**: Manager được sửa — loại vì Manager chỉ ghi đè theo chi nhánh.

## Xóa mềm và trùng tên
- **Quyết định**: cột `deleted_at`; trùng tên kiểm ở ứng dụng (không phân biệt hoa thường, bỏ qua bản ghi đã xóa), kèm cột `name_key` sinh từ tên chữ thường để tăng tốc tra cứu; không đặt unique DB vì xóa mềm cần dùng lại tên.
- **Khác**: unique (name, deleted_at) — MySQL cho phép nhiều NULL nên không chặn trùng; loại.

## Khung giờ
- **Quyết định**: `time_from`, `time_to` kiểu chuỗi (varchar) nullable, nhận/trả `"HH:MM"`; đủ cả hai hoặc không; khác nhau; from > to là qua nửa đêm.
- **Khác**: lưu chuỗi — không so sánh/lọc theo giờ ở DB được; loại.

## "Không xóa khi còn món"
- **Quyết định**: hàm `count_items(category_id)` trong service, hiện trả 0 vì chưa có `menu_items`; C-03 sửa thành đếm thật. Quy tắc quyết định nằm ở hàm thuần `ensure_deletable(item_count)` để kiểm thử độc lập, trả 409 `category_not_empty`.
- **Khác**: tạo sẵn bảng món giả — vi phạm phạm vi; loại.

## Thứ tự
- **Quyết định**: `sort` = max(sort)+1 khi thêm; sắp xếp theo `sort, id`.

## Nhật ký
- Ghi `audit_logs` cho thêm/sửa/xóa (action `category.create|update|delete`) — dùng hàm sẵn có ở N-10.

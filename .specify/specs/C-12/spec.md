# Đặc tả: Phần gắn nhóm tùy chọn trong form món

**Mã PBI**: C-12
**Hạng mục lộ trình**: C-12
**Phạm vi**: FE, 2 giờ. Phụ thuộc: C-07 (xong), C-11 (hợp đồng API).

- FR-001: khi sửa món, form hiện phần "Nhóm tùy chọn" liệt kê nhóm đã gắn theo thứ tự, kèm quy tắc chọn.
- FR-002: chọn nhóm chưa gắn từ danh sách và bấm "Gắn" → `POST /menu/items/{id}/option-groups`.
- FR-003: nút "Bỏ" → `DELETE .../{group}`; nút ↑/↓ → `POST .../reorder` với đủ ids.
- FR-004: khi tạo món mới (chưa có id) chỉ hiện gợi ý "Lưu món trước".
- FR-005: lỗi API hiện thông báo trong phần này, không đóng form.

Không còn điểm cần làm rõ.

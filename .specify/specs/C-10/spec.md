# Đặc tả: Màn nhóm tùy chọn và lựa chọn (FE)

**Mã PBI**: C-10
**Hạng mục lộ trình**: C-10
**Ngày tạo**: 2026-12-06
**Trạng thái**: Nháp

## Mô tả
Owner quản lý nhóm tùy chọn và lựa chọn bên trong trên màn `/admin/menu/option-groups`, dùng API C-09 (`/menu/option-groups...`, chỉ Owner).

## Kịch bản chấp nhận
1. Xem danh sách nhóm kèm lựa chọn (tên, giá cộng thêm, nhãn hết hàng) và mô tả min/max.
2. Thêm/sửa nhóm: tên 1–60 ký tự, min ≥ 0, max ≥ 0, min ≤ max; lỗi 422 hiện dưới ô.
3. Xóa nhóm có xác nhận.
4. Thêm/sửa lựa chọn: tên 1–60 ký tự, giá cộng thêm số nguyên ≥ 0.
5. Đánh dấu hết hàng/còn hàng nhanh; xóa lựa chọn; đổi thứ tự bằng nút lên/xuống (gọi reorder).

## Ngoài phạm vi
Gắn nhóm vào món (C-11), kéo thả, hết lựa chọn theo chi nhánh (E-07), giao diện khách.

## Giả định
Không còn điểm cần làm rõ; kiểu chọn suy ra từ min/max.

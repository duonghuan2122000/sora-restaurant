# Đặc tả: Form món

**Mã PBI**: C-07
**Hạng mục lộ trình**: C-07
**Trạng thái**: Đã thi công (chế độ gọn)

Owner thêm/sửa món của menu chung ngay trên `/admin/menu/items` bằng hộp thoại. Nghiệp vụ: `docs/nghiep-vu.md` mục 4.2; API: C-04 (`POST /menu/items`, `PUT /menu/items/{id}`).

## Kịch bản chấp nhận

1. Bấm "Thêm món" → hộp thoại có: tên, danh mục, giá, giá gốc, mô tả, nhãn (5 nhãn), trạm, trạng thái, khung giờ từ/đến.
2. Thiếu tên/danh mục/giá sai → lỗi dưới ô, không gọi API.
3. Giá gốc ≤ giá bán, mô tả > 300, tên > 80, giờ lẻ cặp → lỗi client theo bảng 4.2.
4. Lưu hợp lệ → gửi giá số nguyên, ô tùy chọn trống là `null`; thành công đóng hộp thoại, tải lại danh sách, báo "Đã thêm món." / "Đã lưu thay đổi.".
5. Nút "Sửa" mở form điền sẵn, lưu bằng PUT.
6. Lỗi 422 từ máy chủ (vd. trùng tên) hiện dưới đúng ô.

## Giả định / ngoài phạm vi

- Làm tròn giá tới 1.000 đ do BE làm (form chỉ ghi chú). Ảnh (C-08), nhóm tùy chọn (C-12), áp dụng chi nhánh (C-16), xóa món: ngoài phạm vi.
- Khung giờ trống = theo danh mục/cả ngày.

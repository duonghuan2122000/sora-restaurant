# Đặc tả: Màn giỏ hàng

**Mã PBI**: F-12
**Hạng mục lộ trình**: F-12
**Phạm vi**: FE · 3 giờ · phụ thuộc F-11 · Tiêu chí: (trống trong lộ trình) → theo mục 3.4 nghiệp vụ

## Yêu cầu (nghiệp vụ mục 3.4, BR-12)
- Route khách `/m/cart` hiện các dòng của store giỏ (F-11): tên món, ghi chú, đơn giá, số lượng, thành tiền dòng.
- Tăng/giảm số lượng (giảm về 0 xóa dòng), xóa dòng, sửa ghi chú (≤ 200 ký tự).
- Hiện tổng tiền; giỏ trống hiện thông báo + nút về menu.
- Nút "Gửi đơn" ở thanh dưới (khóa khi giỏ trống). Màn xác nhận/gửi thuộc H-04, ngoài phạm vi.
- Tên/giá lấy từ dữ liệu giả `fakeCustomerMenu` (chưa nối API thật); món không còn trong menu hiện "Món không còn trong menu".

## Quyết định tự chọn
- Chưa có dữ liệu biến thể/topping trong menu giả → đơn giá = giá món (shortcut, nối khi E-11 có biến thể).
- Đổi ghi chú đổi khóa dòng; nếu trùng dòng khác thì gộp (đúng quy tắc gộp dòng).
- Nút "Gửi đơn" chưa điều hướng (H-04 chưa có).

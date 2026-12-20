# Đặc tả tính năng: Kênh `branch.{id}.menu` — hết món, đổi giá

**Mã PBI**: RT-08
**Hạng mục lộ trình**: RT-08
**Phạm vi**: BE+FE · 3 giờ · phụ thuộc RT-03, E-11, F-07
**Tiêu chí xong**: Menu khách cập nhật ngay (BR-01)

## Yêu cầu
- FR-001: Thao tác ghi làm đổi menu (món, giá, hết món, ghi đè, danh mục, tùy chọn) phát sự kiện lên `branch.{id}.menu`; theo chi nhánh chỉ báo chi nhánh đó, đổi menu chung báo mọi chi nhánh đang hoạt động.
- FR-002: Tự mở bán lại món Tạm hết (00:00) cũng xóa cache và báo.
- FR-003: Trang menu khách đang mở cập nhật ngay, giữ ô tìm; lỗi mạng giữ menu cũ; chi nhánh tạm đóng thì báo.
- FR-004: Nối lại mạng thì tải lại menu (BR-12). Thao tác bị từ chối không phát.

## Quyết định tự chọn (không có người dùng)
- Chỉ nối vào trang menu đang dùng dữ liệu thật (`/m/b/{code}`). Trang menu tại bàn (`CustomerHomeView`), giỏ và xác nhận vẫn dùng dữ liệu giả `fakeCustomerMenu` (chưa hạng mục nào nối API); nối chúng là việc ngoài phạm vi RT-08.
- Sự kiện không mang dữ liệu món; client tải lại qua API (giá luôn do server tính).
- Dùng chung một chỗ phát là `menu_cache::bump` thay vì gọi ở từng handler; đổi khu vực/bàn cũng phát (vô hại).

## Ngoài phạm vi
- Nối API menu cho trang tại bàn; duyệt món riêng (P-04).

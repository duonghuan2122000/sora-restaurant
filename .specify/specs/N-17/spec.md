# Đặc tả tính năng: Layout quản trị

**Mã PBI**: N-17
**Hạng mục lộ trình**: N-17
**Ngày tạo**: 2026-12-05
**Trạng thái**: Sẵn sàng lập kế hoạch

## Mô tả tổng quan

Mọi màn hình quản trị (`/admin/...`) dùng chung một khung: thanh bên chứa menu điều hướng, thanh trên chứa tiêu đề và nút đổi giao diện sáng/tối, vùng nội dung ở giữa. Trên điện thoại thanh bên thu gọn và mở ra bằng nút menu. Các hạng mục màn hình quản trị sau này (A, B, C, D, E, S) chỉ việc đặt nội dung vào khung này.

## Kịch bản & luồng người dùng

### Luồng chính

Người quản lý mở `/admin` trên laptop thấy thanh bên cố định bên trái; trên iPad cũng vậy; trên điện thoại chỉ thấy thanh trên với nút menu, bấm vào thì thanh bên trượt ra, chọn mục thì thanh bên tự đóng.

### Kịch bản chấp nhận

1. **Given** màn hình rộng (>= 1280px) **When** mở `/admin` **Then** thanh bên luôn hiện, không có nút menu.
2. **Given** màn hình iPad (~820px) **When** mở `/admin` **Then** thanh bên hiện cố định, nội dung không tràn ngang.
3. **Given** màn hình điện thoại (~390px) **When** mở `/admin` **Then** thanh bên ẩn, có nút menu; bấm nút thì thanh bên mở kèm lớp phủ.
4. **Given** thanh bên đang mở trên điện thoại **When** bấm lớp phủ, nhấn Esc hoặc chọn một mục **Then** thanh bên đóng.
5. **Given** đang ở một mục **When** nhìn thanh bên **Then** mục hiện tại được làm nổi bật.
6. **Given** thanh trên **When** bấm nút giao diện **Then** đổi sáng/tối/theo hệ thống như N-15.

### Trường hợp biên

- Mục điều hướng chưa có màn hình tương ứng hiển thị mờ, không bấm được (không dẫn tới trang "không tìm thấy").
- Đổi kích thước cửa sổ từ điện thoại sang laptop khi thanh bên đang mở thì lớp phủ không còn che nội dung.

## Yêu cầu chức năng

- **FR-001**: Mọi đường dẫn dưới `/admin` PHẢI hiển thị trong cùng một khung (thanh bên + thanh trên + vùng nội dung).
- **FR-002**: Thanh bên PHẢI liệt kê: Tổng quan, Thực đơn, Chi nhánh, Bàn, Nhân viên, Đơn chờ xác nhận, Báo cáo; mục chưa có màn hình hiển thị mờ.
- **FR-003**: Từ 768px trở lên thanh bên PHẢI cố định; dưới 768px PHẢI ẩn và mở bằng nút menu.
- **FR-004**: Thanh bên trên điện thoại PHẢI đóng khi bấm lớp phủ, nhấn Esc hoặc chuyển trang.
- **FR-005**: Mục đang xem PHẢI được làm nổi bật.
- **FR-006**: Thanh trên PHẢI chứa điều khiển đổi giao diện sáng/tối.
- **FR-007**: Các nút điều khiển PHẢI có nhãn truy cập và dùng được bằng bàn phím.

## Tiêu chí thành công

- **SC-001**: Dùng được, không tràn ngang, ở 390 / 820 / 1280 px.
- **SC-002**: Thêm một màn hình quản trị mới chỉ cần khai báo route con và (nếu cần) một mục điều hướng.
- **SC-003**: Có test tự động cho mở/đóng thanh bên và đánh dấu mục hiện tại.

## Giả định

- Chưa có đăng nhập/phân quyền (A-03); danh sách mục hiện hiển thị đủ cho mọi vai trò, sẽ lọc theo vai trò sau.
- Đường dẫn các mục tương lai: `/admin/menu`, `/admin/branches`, `/admin/tables`, `/admin/staff`, `/admin/orders`, `/admin/reports`.

## Ngoài phạm vi

- Đăng nhập, chọn chi nhánh, lọc mục theo vai trò, nội dung từng màn hình.

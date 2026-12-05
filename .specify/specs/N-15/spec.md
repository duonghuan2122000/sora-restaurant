# Đặc tả tính năng: Router theo bề mặt và chế độ sáng/tối

**Mã PBI**: N-15
**Hạng mục lộ trình**: N-15
**Ngày tạo**: 2026-12-05
**Trạng thái**: Sẵn sàng lập kế hoạch

## Mô tả tổng quan

Ứng dụng có ba bề mặt: khách (`/m/...`), quản trị (`/admin`) và bếp KDS (`/kds`). Hiện mọi đường dẫn nằm chung một file nên nhiều người làm song song sẽ xung đột. Hạng mục này tách danh sách đường dẫn thành từng phần riêng cho mỗi bề mặt, đồng thời thêm chế độ giao diện sáng/tối (theo hệ thống, người dùng có thể đổi và được nhớ lại). Đây là việc chuẩn bị nền: chưa có màn hình nghiệp vụ nào.

## Kịch bản & luồng người dùng

### Luồng chính

Lập trình viên làm màn hình khách chỉ thêm đường dẫn vào phần của bề mặt khách; người làm quản trị/KDS làm tương tự ở phần của mình. Người dùng cuối mở ứng dụng thấy giao diện sáng hoặc tối đúng theo hệ thống, và nếu chọn thủ công thì lựa chọn được giữ ở lần mở sau.

### Kịch bản chấp nhận

1. **Given** ứng dụng đã tách **When** mở `/m/...`, `/admin`, `/kds` **Then** mỗi đường dẫn hiển thị trang tạm của đúng bề mặt đó.
2. **Given** các trang thử nghiệm hiện có (`/`, `/spike/auth`, `/spike/echo`) **When** tách xong **Then** vẫn truy cập được như trước.
3. **Given** hệ thống đang đặt chế độ tối và người dùng chưa chọn gì **When** mở ứng dụng **Then** giao diện tối; hệ thống đặt sáng thì giao diện sáng.
4. **Given** người dùng chọn sáng/tối/theo hệ thống **When** tải lại trang **Then** lựa chọn được giữ nguyên.
5. **Given** đường dẫn không tồn tại **When** mở **Then** hiện trang "không tìm thấy" thay vì trang trắng.

### Trường hợp biên

- Giá trị lưu trước đó không hợp lệ hoặc không đọc được thì quay về "theo hệ thống".
- Hệ thống đổi chế độ khi đang mở ứng dụng và người dùng đang chọn "theo hệ thống" thì giao diện đổi theo.

## Yêu cầu chức năng

- **FR-001**: Mỗi bề mặt (khách `/m`, quản trị `/admin`, KDS `/kds`) PHẢI có một phần đăng ký đường dẫn riêng; phần chung chỉ ghép các phần đó.
- **FR-002**: Thêm đường dẫn cho một bề mặt PHẢI chỉ cần sửa phần của bề mặt đó.
- **FR-003**: Mỗi bề mặt PHẢI có một trang tạm để kiểm chứng đường dẫn hoạt động.
- **FR-004**: Các đường dẫn thử nghiệm hiện có PHẢI giữ nguyên hoạt động.
- **FR-005**: Đường dẫn không khớp PHẢI hiện trang không tìm thấy.
- **FR-006**: Hệ thống PHẢI hỗ trợ ba lựa chọn giao diện: sáng, tối, theo hệ thống (mặc định).
- **FR-007**: Lựa chọn giao diện PHẢI được ghi nhớ giữa các lần mở và áp dụng trước khi vẽ giao diện để không bị nháy sai màu.
- **FR-008**: PHẢI có một điều khiển đổi chế độ dùng lại được ở mọi bề mặt (các layout N-16..N-18 sẽ gắn vào).

## Tiêu chí thành công

- **SC-001**: 3/3 bề mặt có phần đường dẫn riêng; hai bề mặt khác nhau thêm đường dẫn không sửa chung file nào.
- **SC-002**: Mọi bài kiểm tra tự động hiện có vẫn qua và có test mới cho việc chọn/ghi nhớ giao diện.
- **SC-003**: Tải lại trang giữ đúng lựa chọn sáng/tối trong 100% trường hợp thử.
- **SC-004**: Không có khoảnh khắc nháy sai màu khi mở lại ở chế độ tối.

## Giả định

- Quy ước phần đường dẫn: `router/customer.ts`, `router/admin.ts`, `router/kds.ts`.
- Trang tạm chỉ là placeholder, sẽ được layout N-16/N-17/N-18 thay thế.
- KDS ép nền tối là việc của N-18, không làm ở đây.

## Ngoài phạm vi

- Layout, màn hình nghiệp vụ, kiểm tra quyền/đăng nhập cho route (thuộc hạng mục khác).
- Tinh chỉnh bảng màu thương hiệu.

# Đặc tả tính năng: Khu vực của chi nhánh

**Mã PBI**: D-01
**Hạng mục lộ trình**: D-01
**Ngày tạo**: 2026-12-05
**Trạng thái**: Sẵn sàng lập kế hoạch

## Mô tả tổng quan

Mỗi chi nhánh chia chỗ ngồi thành các khu vực (Tầng 1, Sân vườn, Phòng VIP...). Quản lý chi nhánh (và Owner) tạo, đổi tên, sắp xếp thứ tự và xóa khu vực của chi nhánh mình; khu vực của chi nhánh này không lẫn sang chi nhánh khác. Khu vực là nền để sau này gom bàn thành nhóm.

## Kịch bản & luồng người dùng

### Luồng chính

Manager chi nhánh A mở danh sách khu vực của chi nhánh A, thêm "Tầng 1", "Sân vườn", kéo "Sân vườn" lên trước "Tầng 1", đổi tên, và xóa khu vực không còn dùng.

### Kịch bản chấp nhận

1. **Given** chi nhánh chưa có khu vực **When** Manager thêm "Tầng 1" rồi "Sân vườn" **Then** danh sách trả đúng hai khu vực theo thứ tự thêm.
2. **Given** chi nhánh có 3 khu vực **When** Manager gửi thứ tự mới **Then** danh sách trả theo thứ tự mới.
3. **Given** khu vực "Tầng 1" đã có **When** thêm "tầng 1" (khác hoa/thường) trong cùng chi nhánh **Then** bị từ chối vì trùng tên; ở chi nhánh khác thì được.
4. **Given** Manager chỉ được giao chi nhánh A **When** đọc hoặc sửa khu vực chi nhánh B **Then** bị từ chối (không có quyền).
5. **Given** Staff, Kitchen hoặc người chưa đăng nhập **When** gọi bất kỳ thao tác khu vực **Then** bị từ chối.
6. **Given** khu vực còn bàn **When** xóa **Then** bị từ chối, báo hãy chuyển/xóa bàn trước.
7. **Given** Owner **When** thao tác trên khu vực của bất kỳ chi nhánh nào **Then** được phép; chi nhánh không tồn tại thì báo không tìm thấy.

### Trường hợp biên

- Tên chỉ có khoảng trắng, rỗng, hoặc quá 60 ký tự → từ chối.
- Khu vực thuộc chi nhánh khác nhưng gọi qua đường dẫn chi nhánh mình → không tìm thấy.
- Danh sách thứ tự gửi lên thiếu/thừa/trùng khu vực so với hiện có → từ chối, không đổi gì.

## Yêu cầu chức năng

- **FR-001**: Hệ thống PHẢI lưu khu vực gắn với đúng một chi nhánh, gồm tên và thứ tự hiển thị.
- **FR-002**: Hệ thống PHẢI cho xem danh sách khu vực của một chi nhánh theo thứ tự hiển thị.
- **FR-003**: Hệ thống PHẢI cho thêm khu vực; khu vực mới nằm cuối danh sách.
- **FR-004**: Hệ thống PHẢI cho đổi tên khu vực.
- **FR-005**: Hệ thống PHẢI cho sắp xếp lại thứ tự toàn bộ khu vực của chi nhánh trong một thao tác.
- **FR-006**: Hệ thống PHẢI cho xóa khu vực chưa có bàn nào; khu vực còn bàn thì từ chối.
- **FR-007**: Tên khu vực PHẢI dài 1–60 ký tự (sau khi bỏ khoảng trắng đầu/cuối) và không trùng (không phân biệt hoa/thường) trong cùng chi nhánh.
- **FR-008**: Chỉ Owner và Manager được thao tác; Manager chỉ trên chi nhánh được giao.
- **FR-009**: Thêm, đổi tên, sắp xếp, xóa khu vực PHẢI được ghi nhật ký thao tác kèm chi nhánh.

## Tiêu chí thành công

- **SC-001**: 100% thao tác của Manager trên chi nhánh không được giao bị từ chối.
- **SC-002**: Thêm hoặc đổi tên khu vực phản hồi dưới 1 giây trong điều kiện bình thường.
- **SC-003**: Thứ tự khu vực sau khi sắp xếp luôn đúng với thứ tự người dùng gửi, không bao giờ lẫn khu vực của chi nhánh khác.
- **SC-004**: Không có tên khu vực trùng trong cùng chi nhánh.

## Thực thể chính

- **Khu vực**: thuộc một chi nhánh; có tên và thứ tự hiển thị.

## Giả định

- Staff và Kitchen chưa cần đọc khu vực ở hạng mục này; sơ đồ bàn trực tiếp (làn S) sẽ mở quyền đọc khi cần.
- Xóa khu vực là xóa hẳn (không xóa mềm) vì khu vực không gắn lịch sử đơn. Bảng bàn đến ở D-03 nên hiện chưa khu vực nào "còn bàn"; quy tắc được nối vào bảng bàn ở D-03.

## Ngoài phạm vi

- Màn hình quản lý khu vực (D-02).
- Bàn và mã QR (D-03 trở đi).
- Sao chép khu vực khi sao chép chi nhánh (làn B).

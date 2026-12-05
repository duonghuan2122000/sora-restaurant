# Đặc tả tính năng: Lưu trữ thương hiệu và chi nhánh

**Mã PBI**: N-08
**Hạng mục lộ trình**: N-08
**Ngày tạo**: 2026-12-05
**Trạng thái**: Sẵn sàng lập kế hoạch

## Mô tả tổng quan

Hệ thống cần nơi lưu thông tin thương hiệu của chuỗi (một bản ghi duy nhất) và danh sách chi nhánh cùng cấu hình vận hành của từng chi nhánh (giờ mở cửa, ngày nghỉ, bật/tắt nhận món, chế độ xác nhận đơn, trạng thái). Đây là nền dữ liệu cho mọi hạng mục sau (tài khoản, menu, bàn, đơn); hạng mục này chỉ tạo nơi lưu trữ, chưa có màn hình hay API.

## Kịch bản & luồng người dùng

### Luồng chính

Lập trình viên (hoặc quy trình triển khai) chạy cập nhật cấu trúc dữ liệu trên cơ sở dữ liệu trống; hai bảng thương hiệu và chi nhánh xuất hiện đúng cột theo mục 8 của `docs/nghiep-vu.md`. Các hạng mục sau tạo chi nhánh và thương hiệu trên nền này.

### Kịch bản chấp nhận

1. **Given** cơ sở dữ liệu sạch **When** chạy cập nhật cấu trúc **Then** có bảng thương hiệu (tên, logo, ảnh bìa, màu thương hiệu) và bảng chi nhánh (mã, tên, địa chỉ, điện thoại, giờ mở cửa, ngày nghỉ, bật nhận món, tự xác nhận, trạng thái).
2. **Given** thêm một chi nhánh chỉ với mã và tên **When** đọc lại **Then** `auto_confirm` = false, nhận món bật, trạng thái `active`.
3. **Given** đã có chi nhánh mã `q1` **When** thêm chi nhánh khác cũng mã `q1` **Then** bị từ chối.
4. **Given** giờ mở cửa và ngày nghỉ dạng JSON **When** lưu rồi đọc lại **Then** nội dung giữ nguyên.
5. **Given** cập nhật đã chạy **When** hoàn tác rồi chạy lại **Then** thành công, không lỗi.

### Trường hợp biên

- Trạng thái chỉ nhận `active`, `paused`, `closed`.
- Logo, ảnh bìa, màu thương hiệu, địa chỉ, điện thoại, giờ mở cửa, ngày nghỉ được phép trống.
- Việc chỉ có một bản ghi thương hiệu do tầng nghiệp vụ (hạng mục B-01) bảo đảm; hạng mục này không tạo sẵn bản ghi.

## Yêu cầu chức năng

- **FR-001**: Hệ thống PHẢI có bảng thương hiệu gồm tên, logo, ảnh bìa, màu thương hiệu.
- **FR-002**: Hệ thống PHẢI có bảng chi nhánh gồm id, mã, tên, địa chỉ, điện thoại, giờ mở cửa (JSON), ngày nghỉ (JSON), bật nhận món, tự xác nhận, trạng thái.
- **FR-003**: Mã chi nhánh PHẢI duy nhất.
- **FR-004**: `auto_confirm` PHẢI mặc định false; bật nhận món mặc định true; trạng thái mặc định `active`.
- **FR-005**: Trạng thái chi nhánh PHẢI chỉ nhận `active`, `paused`, `closed`.
- **FR-006**: Cập nhật cấu trúc PHẢI hoàn tác được và chạy lại được.
- **FR-007**: Không có cột tenant ở cả hai bảng.

## Tiêu chí thành công

- **SC-001**: 100% cột ở mục 8 cho hai bảng này tồn tại, đối chiếu từng cột.
- **SC-002**: Chi nhánh mới tạo chỉ với mã và tên luôn có tự xác nhận = tắt.
- **SC-003**: Thêm mã chi nhánh trùng bị từ chối trong 100% lần thử.
- **SC-004**: Bộ kiểm thử tự động hiện có và kiểm thử mới đều qua trên cơ sở dữ liệu sạch.

## Thực thể chính

- **Thương hiệu**: tên, logo, ảnh bìa, màu thương hiệu; một bản ghi cho cả chuỗi.
- **Chi nhánh**: mã (duy nhất), tên, địa chỉ, điện thoại, giờ mở cửa, ngày nghỉ, bật nhận món, tự xác nhận, trạng thái.

## Giả định

- "Thông báo đầu menu" (mục 4 nghiệp vụ) không nằm trong bảng mục 8 nên không thuộc hạng mục này; sẽ thêm khi hạng mục liên quan cần.
- Cột thời gian tạo/sửa chuẩn của dự án được thêm theo quy ước chung của các migration hiện có.
- Cấu trúc nội dung giờ mở cửa/ngày nghỉ do hạng mục B-05 quy định; ở đây chỉ lưu JSON tùy ý.

## Ngoài phạm vi

- API, màn hình, seeder, dữ liệu mẫu.
- Hàm tính giờ mở cửa (B-05), kiểm tra định dạng mã chi nhánh an toàn cho URL (B-03).
- Bảng người dùng và phân công chi nhánh (N-09).

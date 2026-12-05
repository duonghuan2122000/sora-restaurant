# Đặc tả tính năng: Dữ liệu mẫu ban đầu

**Mã PBI**: N-11
**Hạng mục lộ trình**: N-11
**Ngày tạo**: 2026-12-05
**Trạng thái**: Sẵn sàng lập kế hoạch

## Mô tả tổng quan

Nhà phát triển cần một cách dựng nhanh dữ liệu mẫu để chạy thử và kiểm thử các tính năng sau: thông tin thương hiệu, hai chi nhánh, và mỗi vai trò (owner, manager, staff, kitchen) có một tài khoản. Chỉ một lệnh là có môi trường dùng được ngay sau khi tạo cấu trúc dữ liệu.

## Kịch bản & luồng người dùng

### Luồng chính

Nhà phát triển chạy một lệnh tạo cấu trúc dữ liệu kèm nạp dữ liệu mẫu trên cơ sở dữ liệu sạch; sau đó có sẵn 1 thương hiệu, 2 chi nhánh, 4 tài khoản (mỗi vai trò một) với phân công chi nhánh hợp lý.

### Kịch bản chấp nhận

1. **Given** cơ sở dữ liệu sạch **When** chạy lệnh tạo cấu trúc kèm nạp mẫu **Then** có đúng 1 bản ghi thương hiệu, 2 chi nhánh, 4 tài khoản (owner, manager, staff, kitchen, mỗi vai trò một).
2. **Given** dữ liệu mẫu đã nạp **When** xem phân công **Then** manager phụ trách cả hai chi nhánh, staff và kitchen mỗi người thuộc một chi nhánh, owner không cần phân công.
3. **Given** dữ liệu mẫu đã nạp **When** kiểm tra mật khẩu tài khoản mẫu **Then** mật khẩu mẫu khớp và được lưu dạng băm, không lưu thô.
4. **Given** dữ liệu mẫu đã nạp **When** chạy nạp mẫu lần nữa **Then** không tạo trùng và không lỗi (số lượng bản ghi giữ nguyên).
5. **Given** chi nhánh mẫu **When** xem cấu hình **Then** mặc định nhân viên xác nhận đơn (không tự xác nhận).

### Trường hợp biên

- Chạy nạp mẫu khi bản ghi mẫu đã có (kể cả đã chỉnh sửa): không ghi đè, không tạo trùng.
- Mật khẩu mẫu chỉ dùng cho phát triển/thử nghiệm, không dùng cho môi trường thật.

## Yêu cầu chức năng

- **FR-001**: Hệ thống PHẢI có một lệnh duy nhất vừa tạo cấu trúc dữ liệu vừa nạp dữ liệu mẫu.
- **FR-002**: Dữ liệu mẫu PHẢI gồm đúng 1 bản ghi thương hiệu.
- **FR-003**: Dữ liệu mẫu PHẢI gồm 2 chi nhánh với mã chi nhánh khác nhau, dạng an toàn cho URL, `auto_confirm` = false.
- **FR-004**: Dữ liệu mẫu PHẢI gồm 4 tài khoản, mỗi vai trò một, đều đang hoạt động, có số điện thoại và email riêng, mật khẩu lưu dạng băm.
- **FR-005**: Manager PHẢI được phân công cả hai chi nhánh; staff và kitchen PHẢI mỗi người thuộc một chi nhánh; owner không phân công.
- **FR-006**: Nạp mẫu PHẢI chạy lại được nhiều lần mà không tạo trùng hoặc lỗi.
- **FR-007**: Nạp mẫu PHẢI tổ chức theo từng làn (thương hiệu/chi nhánh, tài khoản) với một bộ nạp tổng chỉ gọi lần lượt, theo quy ước dự án.
- **FR-008**: Không có cột tenant.

## Tiêu chí thành công

- **SC-001**: Từ cơ sở dữ liệu sạch, một lệnh duy nhất cho ra đủ dữ liệu mẫu trong dưới 1 phút.
- **SC-002**: Số lượng bản ghi sau khi chạy nạp lần thứ hai bằng đúng lần đầu (1 / 2 / 4).
- **SC-003**: 100% tài khoản mẫu có mật khẩu mẫu khớp và không có mật khẩu lưu thô.
- **SC-004**: Toàn bộ kiểm thử tự động qua trên cơ sở dữ liệu sạch.

## Thực thể chính

- **Thương hiệu**, **Chi nhánh**, **Người dùng**, **Phân công chi nhánh** (đã có từ N-08, N-09).

## Giả định

- Thông tin mẫu là dữ liệu giả hợp lý (thương hiệu "Sora", hai chi nhánh ở hai quận khác nhau); mật khẩu mẫu là một giá trị cố định, ghi trong tài liệu cho môi trường phát triển.
- Chỉ dùng cho phát triển/thử nghiệm; việc chặn chạy trên môi trường thật không thuộc hạng mục này.

## Ngoài phạm vi

- Menu, khu vực, bàn, đơn hàng mẫu (các hạng mục sau, ví dụ R-00).
- API hay màn hình đăng nhập.

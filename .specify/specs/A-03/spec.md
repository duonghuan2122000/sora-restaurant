# Đặc tả tính năng: Đăng nhập và phiên làm việc nội bộ

**Mã PBI**: A-03
**Hạng mục lộ trình**: A-03
**Ngày tạo**: 2026-12-05
**Trạng thái**: Sẵn sàng lập kế hoạch

## Mô tả tổng quan

Nhân viên, bếp, quản lý và chủ chuỗi đăng nhập bằng số điện thoại hoặc email cùng mật khẩu để vào khu vực quản trị. Hệ thống ghi nhớ người đang đăng nhập trong lúc làm việc, chặn người chưa đăng nhập vào các trang nội bộ, và khi đăng xuất thì xóa sạch thông tin phiên. Khách gọi món không cần đăng nhập.

## Kịch bản & luồng người dùng

### Luồng chính

Người dùng nội bộ mở trang quản trị, bị chuyển sang màn đăng nhập, nhập số điện thoại/email và mật khẩu, đăng nhập thành công thì vào trang họ định mở ban đầu (hoặc trang chủ quản trị). Trên thanh trên có tên người dùng và nút đăng xuất; bấm đăng xuất thì mọi thông tin phiên bị xóa và họ về màn đăng nhập.

### Kịch bản chấp nhận

1. **Given** chưa đăng nhập **When** mở một trang nội bộ **Then** được chuyển tới màn đăng nhập, và sau khi đăng nhập quay lại đúng trang đã định mở.
2. **Given** ở màn đăng nhập **When** nhập đúng thông tin **Then** vào khu vực quản trị và thấy tên/vai trò của mình.
3. **Given** ở màn đăng nhập **When** nhập sai thông tin **Then** thấy thông báo lỗi tiếng Việt chung (không lộ tài khoản có tồn tại hay không), vẫn ở màn đăng nhập.
4. **Given** đã đăng nhập **When** tải lại trang **Then** vẫn giữ trạng thái đăng nhập.
5. **Given** đã đăng nhập **When** bấm đăng xuất **Then** thông tin phiên bị xóa sạch, về màn đăng nhập, không vào lại được trang nội bộ.
6. **Given** đã đăng nhập **When** mở màn đăng nhập **Then** được chuyển thẳng vào khu vực quản trị.
7. **Given** phiên hết hạn hoặc máy chủ từ chối **When** thực hiện một thao tác **Then** phiên bị xóa và người dùng được đưa về màn đăng nhập.

### Trường hợp biên

- Bỏ trống trường bắt buộc: báo lỗi tại trường, không gửi yêu cầu.
- Bấm đăng nhập nhiều lần liên tiếp: chỉ gửi một yêu cầu, nút bị khóa khi đang xử lý.
- Tài khoản bị vô hiệu hóa hoặc bị khóa tạm: hiện thông báo từ máy chủ.
- Mất mạng khi đăng nhập: báo lỗi kết nối, cho thử lại.
- Đường dẫn quay lại sau đăng nhập chỉ chấp nhận trang nội bộ của hệ thống, không nhận địa chỉ ngoài.
- Dùng tốt ở 390 / 820 / 1280 px.

## Yêu cầu chức năng

- **FR-001**: Hệ thống PHẢI có màn đăng nhập nhận số điện thoại hoặc email và mật khẩu.
- **FR-002**: Hệ thống PHẢI kiểm tra trường bắt buộc trước khi gửi và hiển thị lỗi từng trường.
- **FR-003**: Hệ thống PHẢI hiển thị thông báo lỗi chung khi đăng nhập thất bại, không tiết lộ tài khoản có tồn tại hay không.
- **FR-004**: Hệ thống PHẢI lưu thông tin người đăng nhập (tên, vai trò, chi nhánh được giao) trong suốt phiên và khôi phục sau khi tải lại trang.
- **FR-005**: Hệ thống PHẢI chặn mọi trang nội bộ với người chưa đăng nhập, chuyển tới màn đăng nhập và nhớ trang định mở để quay lại sau khi đăng nhập.
- **FR-006**: Người dùng PHẢI có thể đăng xuất; đăng xuất PHẢI xóa sạch thông tin phiên khỏi ứng dụng, kể cả khi máy chủ không phản hồi.
- **FR-007**: Hệ thống PHẢI xóa phiên và đưa về màn đăng nhập khi máy chủ báo chưa xác thực.
- **FR-008**: Người đã đăng nhập mở màn đăng nhập PHẢI được chuyển vào khu vực quản trị.
- **FR-009**: Trang dành cho khách (quét QR) PHẢI không yêu cầu đăng nhập.
- **FR-010**: Nút đăng nhập PHẢI bị khóa khi đang xử lý để tránh gửi trùng.
- **FR-011**: Thanh trên khu vực quản trị PHẢI hiện tên người dùng và nút đăng xuất.

## Tiêu chí thành công

- **SC-001**: Người dùng hoàn tất đăng nhập trong dưới 30 giây.
- **SC-002**: 100% truy cập trang nội bộ khi chưa đăng nhập bị chuyển tới màn đăng nhập.
- **SC-003**: Sau đăng xuất, không còn dữ liệu phiên nào trên ứng dụng (kiểm chứng bằng kiểm thử tự động).
- **SC-004**: Màn đăng nhập dùng được, không cuộn ngang ở 390, 820 và 1280 px.

## Thực thể chính

- **Người dùng đang đăng nhập**: mã, tên, email, số điện thoại, vai trò, danh sách chi nhánh được giao (mã, tên, khu bếp/quầy).

## Giả định

- Máy chủ đăng nhập (A-01, đã xong) cung cấp đăng nhập, đăng xuất, thông tin người đang đăng nhập theo cookie phiên.
- Bề mặt bếp (KDS) cũng cần đăng nhập nhưng vai trò bếp chưa có luồng riêng; chặn route áp dụng cho `/admin` và `/kds`, không cho `/m` và trang chủ (tự chọn phương án ít rủi ro).
- Chặn route chỉ theo trạng thái đăng nhập; phân quyền theo vai trò thuộc hạng mục khác.
- Sau đăng nhập không có trang định mở thì vào `/admin` (bếp vào `/kds`).

## Ngoài phạm vi

- Chọn chi nhánh làm việc (A-06), phân quyền theo vai trò (A-04), khóa đăng nhập sai (A-02), quên/đổi mật khẩu.

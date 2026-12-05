# Đặc tả tính năng: Thu hồi phiên đăng nhập khi khóa hoặc đặt lại mật khẩu

**Mã PBI**: A-12
**Hạng mục lộ trình**: A-12
**Ngày tạo**: 2026-12-05
**Trạng thái**: Sẵn sàng lập kế hoạch

## Mô tả tổng quan

A-09 cho phép Owner/Manager khóa tài khoản và đặt lại mật khẩu nhân viên, nhưng yêu cầu "phiên đang đăng nhập bị thu hồi" (FR-002, FR-003 của A-09) chưa được đảm bảo cho các phiên đã đăng nhập từ trước. Hạng mục này đóng khoảng trống đó: sau khi khóa hoặc đặt lại mật khẩu, mọi phiên đang mở của người bị tác động bị đăng xuất ở yêu cầu kế tiếp.

## Kịch bản & luồng người dùng

### Luồng chính

1. Nhân viên đang đăng nhập (có thể trên nhiều thiết bị).
2. Owner/Manager khóa tài khoản đó hoặc đặt lại mật khẩu của họ.
3. Yêu cầu kế tiếp của nhân viên, từ bất kỳ phiên nào đã đăng nhập trước thao tác, bị từ chối như chưa đăng nhập.
4. Nhân viên chỉ vào lại được khi tài khoản hoạt động và đăng nhập mới (mật khẩu mới nếu đã đặt lại).

### Kịch bản chấp nhận

1. **Given** nhân viên có phiên đã đăng nhập **When** Owner khóa tài khoản **Then** yêu cầu kế tiếp của phiên đó trả 401 `unauthenticated`.
2. **Given** nhân viên có phiên đã đăng nhập **When** đặt lại mật khẩu **Then** yêu cầu kế tiếp của phiên cũ trả 401; đăng nhập lại bằng mật khẩu mới được.
3. **Given** nhân viên có nhiều phiên (nhiều thiết bị) **When** khóa hoặc đặt lại mật khẩu **Then** tất cả phiên đều bị đăng xuất.
4. **Given** người khác đang đăng nhập (kể cả người thao tác) **When** khóa/đặt lại mật khẩu cho nhân viên **Then** phiên của họ không bị ảnh hưởng.
5. **Given** nhân viên bị khóa rồi được mở khóa **Then** phiên cũ không tự sống lại; phải đăng nhập mới.

### Trường hợp biên

- Khóa người đã khóa hoặc đặt lại mật khẩu khi đã khóa: vẫn thu hồi, không lỗi.
- Thao tác bị từ chối (403/404/422) thì không thu hồi phiên của ai.

## Yêu cầu chức năng

- **FR-001**: Khi khóa tài khoản, hệ thống PHẢI thu hồi mọi phiên đang mở của tài khoản đó, kể cả phiên đăng nhập trước thao tác; yêu cầu kế tiếp bị từ chối 401.
- **FR-002**: Khi đặt lại mật khẩu, hệ thống PHẢI thu hồi mọi phiên đang mở của tài khoản đó tương tự.
- **FR-003**: Phiên của người dùng khác không bị ảnh hưởng.
- **FR-004**: Thao tác thất bại không thu hồi phiên.
- **FR-005**: Đăng nhập mới sau thu hồi (tài khoản hoạt động, mật khẩu đúng) vẫn dùng được bình thường.

## Tiêu chí thành công

- **SC-001**: 100% phiên cũ của người bị khóa/đặt lại mật khẩu bị từ chối ở yêu cầu kế tiếp trong kiểm thử.
- **SC-002**: 0 phiên của người khác bị đăng xuất nhầm trong kiểm thử.
- **SC-003**: Các kiểm thử A-07/A-09 hiện có vẫn qua.

## Thực thể chính

- **Người dùng (users)** và phiên đăng nhập của họ; không thêm chức năng người dùng mới.

## Giả định

- Quyết định tự chọn: phạm vi chỉ BE, không đổi API công khai hay giao diện.
- Thu hồi áp dụng cho phiên của đúng tài khoản bị tác động; mở khóa không cần thu hồi thêm.

## Ngoài phạm vi

- Màn hình quản lý phiên, "đăng xuất mọi thiết bị" do người dùng tự bấm, tự đổi mật khẩu.

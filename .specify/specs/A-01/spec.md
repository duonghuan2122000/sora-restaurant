# Đặc tả tính năng: Đăng nhập, đăng xuất và thông tin người đang đăng nhập

**Mã PBI**: A-01
**Hạng mục lộ trình**: A-01
**Ngày tạo**: 2026-12-05
**Trạng thái**: Sẵn sàng lập kế hoạch

## Mô tả tổng quan

Nhân viên, bếp, quản lý và chủ chuỗi (các vai trò nội bộ) cần đăng nhập để dùng màn hình quản trị và màn hình bếp. Hạng mục này cung cấp đăng nhập bằng số điện thoại hoặc email cùng mật khẩu, đăng xuất, và cho phép giao diện hỏi "ai đang đăng nhập, vai trò gì, thuộc chi nhánh nào". Khách quét QR không đăng nhập nên không thuộc phạm vi này.

## Kịch bản & luồng người dùng

### Luồng chính

Người dùng nội bộ nhập số điện thoại hoặc email cùng mật khẩu. Hệ thống kiểm tra đúng tài khoản và mật khẩu, tài khoản đang hoạt động, rồi mở phiên đăng nhập. Sau đó giao diện lấy thông tin người đang đăng nhập (họ tên, vai trò, danh sách chi nhánh được giao) để hiển thị và quyết định quyền truy cập. Khi đăng xuất, phiên bị hủy và mọi yêu cầu sau đó cần đăng nhập lại.

### Kịch bản chấp nhận

1. **Given** tài khoản hoạt động có số điện thoại và mật khẩu đúng, **When** người dùng đăng nhập, **Then** hệ thống mở phiên và trả về thông tin người dùng gồm họ tên, vai trò và danh sách chi nhánh được giao.
2. **Given** tài khoản hoạt động có email và mật khẩu đúng, **When** người dùng đăng nhập bằng email, **Then** đăng nhập thành công tương tự.
3. **Given** mật khẩu sai hoặc tài khoản không tồn tại, **When** người dùng đăng nhập, **Then** hệ thống từ chối với cùng một thông báo chung, không tiết lộ tài khoản có tồn tại hay không.
4. **Given** tài khoản có `active = false`, **When** người dùng đăng nhập với mật khẩu đúng, **Then** hệ thống từ chối và không mở phiên.
5. **Given** người dùng đang có phiên hợp lệ, **When** gọi thông tin người đang đăng nhập, **Then** nhận đúng thông tin của chính họ.
6. **Given** người dùng đang có phiên hợp lệ, **When** đăng xuất, **Then** phiên bị hủy và gọi thông tin người đang đăng nhập bị từ chối.
7. **Given** chưa đăng nhập, **When** gọi thông tin người đang đăng nhập, **Then** hệ thống từ chối.

### Trường hợp biên

- Tài khoản bị tắt (`active = false`) sau khi đã có phiên: phiên hiện tại không còn dùng được ở yêu cầu kế tiếp.
- Người dùng không được giao chi nhánh nào: đăng nhập vẫn được, danh sách chi nhánh rỗng.
- Đăng nhập bằng số điện thoại/email có khoảng trắng hoặc khác chữ hoa/thường: được chuẩn hóa trước khi tra cứu email.
- Mật khẩu không bao giờ được trả lại trong bất kỳ phản hồi nào hoặc ghi vào nhật ký.

## Yêu cầu chức năng

- **FR-001**: Hệ thống PHẢI cho đăng nhập bằng số điện thoại hoặc email cùng mật khẩu.
- **FR-002**: Hệ thống PHẢI lưu mật khẩu dưới dạng băm an toàn, không bao giờ lưu hay trả về mật khẩu dạng rõ.
- **FR-003**: Hệ thống PHẢI từ chối đăng nhập khi tài khoản có `active = false`, kể cả khi mật khẩu đúng.
- **FR-004**: Hệ thống PHẢI trả cùng một thông báo lỗi chung cho sai mật khẩu và tài khoản không tồn tại.
- **FR-005**: Hệ thống PHẢI cho đăng xuất, hủy phiên hiện tại.
- **FR-006**: Hệ thống PHẢI trả thông tin người đang đăng nhập gồm họ tên, vai trò và danh sách chi nhánh được giao (mã và tên).
- **FR-007**: Hệ thống PHẢI từ chối mọi yêu cầu cần đăng nhập khi không có phiên hợp lệ.
- **FR-008**: Hệ thống PHẢI trả lỗi theo quy ước JSON đã chốt ở N-12 (mã lỗi, thông báo tiếng Việt).

## Tiêu chí thành công

- **SC-001**: Người dùng hợp lệ đăng nhập và thấy đúng vai trò cùng chi nhánh của mình trong một lần gọi.
- **SC-002**: 100% tài khoản `active = false` bị từ chối đăng nhập trong kiểm thử.
- **SC-003**: Không có phản hồi hay nhật ký nào chứa mật khẩu dạng rõ trong kiểm thử.
- **SC-004**: Sai mật khẩu và tài khoản không tồn tại cho ra cùng một thông báo lỗi.

## Thực thể chính

- **Người dùng (users)**: họ tên, số điện thoại hoặc email, mật khẩu đã băm, vai trò (owner / manager / staff / kitchen), cờ `active`.
- **Chi nhánh được giao (user_branches)**: quan hệ người dùng với chi nhánh, kèm trạm bếp nếu có.

## Giả định

- Danh sách vai trò và bảng `users`, `user_branches` đã có từ N-09; không thêm cột mới trong hạng mục này.
- Cơ chế phiên (cookie hay token) theo kết luận của N-01; chi tiết triển khai không nằm trong đặc tả này.
- Thuật toán băm mật khẩu là argon2 hoặc bcrypt theo tiêu chí của lộ trình; chọn cụ thể ở bước lập kế hoạch.
- Đăng nhập theo chi nhánh (chọn chi nhánh khi được giao nhiều) và phân quyền theo route thuộc A-03 và A-04, không thuộc hạng mục này.
- Khóa tạm khi đăng nhập sai nhiều lần thuộc A-02, không thuộc hạng mục này.

## Ngoài phạm vi

- Giới hạn số lần đăng nhập sai (A-02).
- Màn hình đăng nhập và lưu phiên ở frontend (A-03).
- Middleware kiểm vai trò theo nhóm route (A-04).
- Khách không đăng nhập, quét QR.
- Đăng ký tài khoản, đổi mật khẩu, quên mật khẩu.

# Đặc tả tính năng: Quy ước lỗi JSON

**Mã PBI**: N-12
**Hạng mục lộ trình**: N-12
**Ngày tạo**: 2026-12-05
**Trạng thái**: Sẵn sàng lập kế hoạch

## Mô tả tổng quan

Mọi lỗi mà API trả về cho ứng dụng khách (web khách quét QR, màn nhân viên, bếp, quản trị) cần có cùng một dạng: có mã lỗi ổn định để giao diện phân nhánh xử lý, có thông báo tiếng Việt đọc được ngay, và với lỗi nhập liệu thì chỉ rõ từng trường sai. Hạng mục này chốt quy ước đó và cung cấp một kiểu lỗi dùng chung để các làn khác (đăng nhập, gọi món, bàn...) dùng lại, thay vì mỗi nơi tự chế một kiểu. Đây là việc nền, người dùng cuối chỉ thấy gián tiếp qua thông báo lỗi nhất quán, dễ hiểu.

## Kịch bản & luồng người dùng

### Luồng chính

Khi một yêu cầu thất bại, ứng dụng khách nhận được phản hồi lỗi có dạng thống nhất: mã lỗi dạng chữ ổn định, thông báo tiếng Việt, và (nếu là lỗi nhập liệu) danh sách thông báo theo từng trường. Ứng dụng dùng mã lỗi để quyết định hành vi và hiện thông báo cho người dùng; với lỗi theo trường thì hiện ngay dưới ô nhập tương ứng.

### Kịch bản chấp nhận

1. **Given** một yêu cầu gửi dữ liệu thiếu hoặc sai trường **When** hệ thống kiểm tra **Then** phản hồi báo lỗi nhập liệu, kèm thông báo tiếng Việt cho từng trường sai (một trường có thể có nhiều thông báo).
2. **Given** yêu cầu chưa đăng nhập hoặc không đủ quyền **When** hệ thống từ chối **Then** phản hồi có mã lỗi riêng cho "chưa đăng nhập" và "không có quyền", thông báo tiếng Việt.
3. **Given** tài nguyên không tồn tại **When** yêu cầu **Then** phản hồi có mã lỗi "không tìm thấy" và thông báo tiếng Việt.
4. **Given** lỗi nghiệp vụ do một làn khác định nghĩa (ví dụ bàn đã đóng, món hết) **When** làn đó trả lỗi **Then** nó chỉ cần chọn mã lỗi + thông báo, phần còn lại của phản hồi do kiểu lỗi chung dựng nên.
5. **Given** lỗi hệ thống không lường trước **When** xảy ra **Then** phản hồi có mã lỗi chung và thông báo tiếng Việt thân thiện, không lộ chi tiết nội bộ.
6. **Given** đường dẫn API không tồn tại hoặc phương thức không được hỗ trợ **When** gọi **Then** nhận lỗi cùng dạng JSON, không phải trang lỗi dạng khác.

### Trường hợp biên

- Lỗi nhập liệu không có trường nào cụ thể (ví dụ nội dung gửi lên không phải JSON hợp lệ): vẫn trả mã lỗi nhập liệu, phần theo trường để trống.
- Mã trạng thái phản hồi phải phù hợp loại lỗi, để công cụ giám sát và ứng dụng phân loại được.
- Tên trường trong lỗi theo trường trùng tên trường ở dữ liệu gửi lên, để giao diện gắn đúng ô.

## Yêu cầu chức năng

- **FR-001**: Mọi phản hồi lỗi từ API PHẢI cùng một cấu trúc gồm: mã lỗi (chuỗi ổn định), thông báo tiếng Việt, và phần lỗi theo trường (chỉ khi là lỗi nhập liệu).
- **FR-002**: Hệ thống PHẢI có tập mã lỗi chung tối thiểu: nhập liệu không hợp lệ, chưa đăng nhập, không có quyền, không tìm thấy, xung đột, quá nhiều yêu cầu, và lỗi hệ thống.
- **FR-003**: Lỗi nhập liệu PHẢI trả danh sách thông báo tiếng Việt theo từng tên trường.
- **FR-004**: Các làn khác PHẢI có thể tạo lỗi nghiệp vụ riêng bằng cách cung cấp mã lỗi, thông báo và mã trạng thái, mà không tự dựng cấu trúc phản hồi.
- **FR-005**: Lỗi hệ thống không lường trước PHẢI trả thông báo chung, KHÔNG lộ chi tiết nội bộ (đường dẫn, câu truy vấn, thông điệp ngoại lệ).
- **FR-006**: Đường dẫn không tồn tại và phương thức không hỗ trợ trên API PHẢI trả lỗi cùng dạng.
- **FR-007**: Quy ước (cấu trúc, danh sách mã lỗi chung, cách thêm mã lỗi mới, ví dụ phản hồi) PHẢI được mô tả trong tài liệu dự án.
- **FR-008**: Có kiểm thử tự động bao phủ từng loại lỗi chung ở trên.

## Tiêu chí thành công

- **SC-001**: 100% loại lỗi chung (FR-002) có kiểm thử tự động xác nhận đúng cấu trúc, mã lỗi, trạng thái và thông báo tiếng Việt.
- **SC-002**: Một lập trình viên làn khác thêm được lỗi nghiệp vụ mới trong dưới 5 phút chỉ bằng đọc tài liệu quy ước.
- **SC-003**: Không phản hồi lỗi nào chứa thông báo tiếng Anh mặc định của khung phần mềm hoặc chi tiết nội bộ.
- **SC-004**: Giao diện (N-13) đọc được lỗi theo trường mà không cần xử lý riêng từng màn.

## Thực thể chính

- **Lỗi API**: mã lỗi, thông báo tiếng Việt, tùy chọn lỗi theo trường (tên trường → danh sách thông báo).

## Giả định

- Chỉ dùng tiếng Việt cho thông báo; chưa đa ngôn ngữ.
- Mã lỗi viết dạng chữ thường có gạch dưới (ví dụ `validation_failed`), ổn định, không đổi sau khi công bố.
- Không thêm mã lỗi nghiệp vụ cụ thể của các làn khác (bàn, món, đơn...) ở hạng mục này; chúng được thêm khi làn đó làm.
- Phần đọc lỗi phía giao diện thuộc hạng mục N-13.

## Ngoài phạm vi

- Phía giao diện đọc và hiển thị lỗi (N-13).
- Mã lỗi nghiệp vụ riêng của từng làn.
- Ghi nhật ký/giám sát lỗi và đa ngôn ngữ.

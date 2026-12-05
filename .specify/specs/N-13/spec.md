# Đặc tả tính năng: Đọc lỗi API và hiện lỗi theo trường

**Mã PBI**: N-13
**Hạng mục lộ trình**: N-13
**Ngày tạo**: 2026-12-05
**Trạng thái**: Sẵn sàng lập kế hoạch

## Mô tả tổng quan

Khi một yêu cầu gửi lên máy chủ thất bại, giao diện cần hiểu lỗi theo đúng quy ước chung (N-12) thay vì chỉ biết "yêu cầu lỗi": biết mã lỗi để quyết định xử lý, có thông báo tiếng Việt để hiện cho người dùng, và với lỗi nhập liệu thì hiện thông báo ngay dưới đúng ô nhập bị sai. Đây là việc nền cho mọi form của khách, nhân viên, bếp và quản trị; các màn sau chỉ việc dùng lại.

## Kịch bản & luồng người dùng

### Luồng chính

Người dùng gửi một form (ví dụ đăng nhập). Máy chủ trả lỗi nhập liệu kèm thông báo theo trường. Giao diện hiện thông báo tiếng Việt ngay dưới từng ô sai và một thông báo chung nếu có; khi người dùng sửa ô đó, thông báo của ô ấy biến mất. Với lỗi khác (chưa đăng nhập, không có quyền, không tìm thấy, hệ thống...), giao diện lấy được mã lỗi và thông báo tiếng Việt để hiện hoặc phân nhánh.

### Kịch bản chấp nhận

1. **Given** máy chủ trả lỗi nhập liệu có thông báo cho các trường **When** form nhận lỗi **Then** mỗi ô hiện đúng thông báo của nó (nhiều thông báo thì hiện đầy đủ), ô không sai không hiện gì.
2. **Given** lỗi theo trường đang hiện **When** người dùng sửa ô đó **Then** thông báo của ô đó được xóa, các ô khác giữ nguyên.
3. **Given** máy chủ trả lỗi có mã và thông báo tiếng Việt **When** giao diện bắt lỗi **Then** đọc được mã lỗi, thông báo và trạng thái để hiện hoặc phân nhánh.
4. **Given** phản hồi lỗi không đúng quy ước (trang lỗi khác dạng, mất mạng, nội dung không đọc được) **When** giao diện bắt lỗi **Then** vẫn nhận lỗi với thông báo tiếng Việt chung, không hiện chữ tiếng Anh hay chi tiết kỹ thuật.
5. **Given** lỗi nhập liệu có tên trường lồng nhau (ví dụ `items.0.quantity`) **When** form nhận lỗi **Then** thông báo gắn đúng ô theo đúng tên đó.
6. **Given** form gửi lại sau khi đã sửa **When** bắt đầu gửi **Then** lỗi cũ của lần gửi trước được xóa.

### Trường hợp biên

- Lỗi nhập liệu không có trường cụ thể: chỉ hiện thông báo chung.
- Lỗi theo trường có tên trường không có ô tương ứng trên form: vẫn hiện được ở thông báo chung để người dùng không bị mất thông tin.
- Lỗi chưa đăng nhập (đã được xử lý riêng ở luồng đăng nhập) vẫn đọc được mã `unauthenticated`.

## Yêu cầu chức năng

- **FR-001**: Giao diện PHẢI đọc phản hồi lỗi của API theo quy ước N-12 và cung cấp cho nơi gọi: trạng thái, mã lỗi, thông báo tiếng Việt, lỗi theo trường.
- **FR-002**: Khi phản hồi lỗi không đúng quy ước hoặc không có phản hồi, giao diện PHẢI quy về một lỗi có thông báo tiếng Việt chung, mã lỗi chung và trạng thái phù hợp (0 nếu mất kết nối).
- **FR-003**: Cách xử lý lỗi hiện có (kiểm tra theo trạng thái, ví dụ 401 khi lấy thông tin người dùng) PHẢI tiếp tục hoạt động.
- **FR-004**: Form PHẢI hiện được thông báo theo từng trường ngay dưới ô nhập tương ứng, hỗ trợ nhiều thông báo cho một trường và tên trường lồng nhau.
- **FR-005**: Thông báo của một trường PHẢI được xóa khi người dùng sửa trường đó; toàn bộ lỗi PHẢI được xóa khi gửi lại.
- **FR-006**: Có thành phần dùng chung để các màn sau gắn lỗi theo trường mà không phải tự xử lý từng màn.
- **FR-007**: Có kiểm thử tự động cho phần đọc lỗi, gồm lỗi nhập liệu, lỗi có mã, phản hồi sai quy ước và mất kết nối.

## Tiêu chí thành công

- **SC-001**: 100% loại lỗi chung trong quy ước N-12 được kiểm thử tự động xác nhận đọc đúng mã, thông báo và lỗi theo trường.
- **SC-002**: Mọi tình huống lỗi (kể cả sai quy ước, mất mạng) đều cho ra thông báo tiếng Việt; không có trường hợp nào người dùng thấy chữ tiếng Anh mặc định hay chi tiết nội bộ.
- **SC-003**: Một lập trình viên làm form mới hiện được lỗi theo trường trong dưới 5 phút mà không cần viết xử lý đọc lỗi riêng.

## Thực thể chính

- **Lỗi API ở giao diện**: trạng thái, mã lỗi, thông báo tiếng Việt, tùy chọn lỗi theo trường (tên trường → danh sách thông báo).

## Giả định

- Quy ước lỗi là hợp đồng trong `.specify/specs/N-12/contracts/error-response.md`.
- Chưa có màn form thật nào (đăng nhập thuộc làn khác); hạng mục này cung cấp phần dùng chung và kiểm thử, chưa gắn vào màn cụ thể.
- Thông báo chung khi sai quy ước là tiếng Việt cố định.

## Ngoài phạm vi

- Gắn vào từng màn cụ thể (thuộc các hạng mục làn tương ứng).
- Thông báo toast toàn cục, thử lại tự động, đa ngôn ngữ.
- Mã lỗi nghiệp vụ riêng của từng làn.

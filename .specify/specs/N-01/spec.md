# Đặc tả tính năng: Spike xác thực cho frontend tách riêng

**Mã PBI**: N-01
**Hạng mục lộ trình**: N-01
**Ngày tạo**: 2026-12-05
**Trạng thái**: Sẵn sàng lập kế hoạch

## Mô tả tổng quan

Giao diện (Vue) và máy chủ API chạy tách riêng. Cần chốt **một** cách để người dùng nội bộ (owner, manager, staff, kitchen) đăng nhập và giữ trạng thái đăng nhập khi gọi API từ giao diện, và chứng minh bằng một thử nghiệm chạy được. Kết luận được ghi vào tài liệu để các hạng mục đăng nhập (A-01), kênh thời gian thực riêng tư (N-05) và mọi API quản trị dựa vào đó. Đây là spike: kết quả chính là quyết định có bằng chứng, không phải tính năng hoàn chỉnh cho người dùng cuối.

## Kịch bản & luồng người dùng

### Luồng chính

Một người dùng nội bộ thử nghiệm mở giao diện, đăng nhập bằng tài khoản thử, sau đó giao diện gọi một API yêu cầu đăng nhập và hiển thị thông tin người đang đăng nhập. Khi chưa đăng nhập hoặc đã đăng xuất, cùng lời gọi đó bị từ chối.

### Kịch bản chấp nhận

1. **Given** chưa đăng nhập **When** giao diện gọi API yêu cầu đăng nhập **Then** bị từ chối với trạng thái "chưa xác thực" và giao diện nhận biết được.
2. **Given** tài khoản thử hợp lệ **When** đăng nhập từ giao diện **Then** đăng nhập thành công và API yêu cầu đăng nhập trả về đúng thông tin tài khoản đó.
3. **Given** sai mật khẩu **When** đăng nhập **Then** bị từ chối, không có trạng thái đăng nhập nào được tạo.
4. **Given** đang đăng nhập **When** đăng xuất rồi gọi lại API yêu cầu đăng nhập **Then** bị từ chối.
5. **Given** giao diện và API chạy ở hai địa chỉ khác nhau **When** thực hiện luồng 1–4 **Then** kết quả như nhau (không bị trình duyệt chặn).

### Trường hợp biên

- Giao diện gọi từ một nguồn không được phép → bị từ chối, không lộ dữ liệu.
- Phiên/thông tin đăng nhập hết hạn giữa chừng → giao diện nhận biết là chưa đăng nhập.
- Tải lại trang khi đang đăng nhập → vẫn giữ trạng thái đăng nhập (hoặc ghi rõ nếu phương án chọn không làm được).

## Yêu cầu chức năng

- **FR-001**: Hệ thống PHẢI cho phép đăng nhập bằng tài khoản thử từ giao diện tách riêng và từ chối thông tin sai.
- **FR-002**: Hệ thống PHẢI có ít nhất một API chỉ trả dữ liệu khi đã đăng nhập, và từ chối khi chưa đăng nhập.
- **FR-003**: Giao diện PHẢI gọi được API đó thành công sau khi đăng nhập, và nhận biết được trạng thái bị từ chối.
- **FR-004**: Hệ thống PHẢI cho phép đăng xuất và sau đó từ chối API yêu cầu đăng nhập.
- **FR-005**: Hệ thống PHẢI chỉ chấp nhận lời gọi từ nguồn giao diện được cấu hình.
- **FR-006**: Kết luận PHẢI được ghi vào `docs/`: phương án đã chọn (cookie phiên hay token), lý do, so sánh ngắn với phương án còn lại, cấu hình cần thiết, cách dùng cho xác thực kênh thời gian thực (N-05), rủi ro bảo mật còn lại.
- **FR-007**: Thử nghiệm PHẢI có bằng chứng chạy lại được (kiểm thử tự động và/hoặc ảnh chụp kết quả).

## Tiêu chí thành công

- **SC-001**: 100% kịch bản chấp nhận 1–5 đạt khi chạy với giao diện và API ở hai địa chỉ khác nhau.
- **SC-002**: Người đọc `docs/` xác định được phương án đã chọn và các bước cấu hình trong dưới 5 phút, không cần hỏi thêm.
- **SC-003**: Hạng mục A-01 và N-05 bắt đầu được mà không cần quyết định thêm về cách xác thực.
- **SC-004**: Toàn bộ spike hoàn tất trong dưới 4 giờ làm việc.

## Thực thể chính

- **Tài khoản thử**: tên đăng nhập/email, mật khẩu băm; chỉ dùng cho spike, bảng người dùng và vai trò đầy đủ thuộc N-09/A-01.

## Giả định

- Ưu tiên phương án ít rủi ro nhất cho ứng dụng nội bộ do một chủ chuỗi vận hành; spike quyết định dựa trên thử nghiệm và khả năng của framework phiên bản đã ghim.
- Giao diện và API ở môi trường thật cùng tên miền gốc (khác cổng/tên miền con); thử nghiệm mô phỏng tình huống khác nguồn.
- Khách xem menu không đăng nhập, không thuộc phạm vi.
- Spike dùng dữ liệu thử tối thiểu, không phụ thuộc N-09.

## Ngoài phạm vi

- Quản lý người dùng, vai trò, phân quyền theo chi nhánh (N-09, A-xx).
- Xác thực kênh thời gian thực (N-05; spike chỉ ghi hướng dùng).
- Quên mật khẩu, khóa tài khoản, giao diện đăng nhập hoàn chỉnh.

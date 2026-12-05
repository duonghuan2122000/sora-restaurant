# Đặc tả tính năng: Giới hạn số lần đăng nhập sai

**Mã PBI**: A-02
**Hạng mục lộ trình**: A-02
**Ngày tạo**: 2026-12-05
**Trạng thái**: Đã triển khai

## Mô tả tổng quan

Đăng nhập nội bộ (A-01) đang cho thử mật khẩu không giới hạn, kẻ xấu có thể dò mật khẩu nhân viên. Hạng mục này khóa tạm việc đăng nhập khi sai quá nhiều lần, đếm theo cặp **tài khoản + địa chỉ IP** và theo riêng **địa chỉ IP**, rồi tự mở lại sau một khoảng thời gian.

## Kịch bản & luồng người dùng

### Luồng chính

Người dùng nhập sai mật khẩu. Mỗi lần sai được đếm cho cặp (tài khoản đã nhập, IP) và cho IP. Khi số lần sai trong cửa sổ thời gian đạt ngưỡng, mọi lần thử đăng nhập tiếp theo từ phía bị khóa bị từ chối với thông báo "thử lại sau", kèm số giây phải chờ, kể cả khi mật khẩu đúng. Hết thời gian chờ, người dùng đăng nhập lại bình thường. Đăng nhập thành công xóa bộ đếm của cặp tài khoản + IP đó.

### Kịch bản chấp nhận

1. **Given** một tài khoản từ một IP đã sai 4 lần, **When** sai lần thứ 5, **Then** hệ thống vẫn trả lỗi sai thông tin đăng nhập như thường; **When** thử lần thứ 6 (kể cả mật khẩu đúng), **Then** bị từ chối với lỗi "quá nhiều lần thử" kèm thời gian chờ.
2. **Given** cặp tài khoản + IP đang bị khóa, **When** hết thời gian khóa, **Then** đăng nhập đúng mật khẩu thành công.
3. **Given** tài khoản đã sai 3 lần, **When** đăng nhập đúng, **Then** bộ đếm của cặp đó về 0.
4. **Given** cặp tài khoản A + IP X bị khóa, **When** cùng tài khoản A đăng nhập từ IP Y, hoặc tài khoản B đăng nhập từ IP X (chưa chạm ngưỡng theo IP), **Then** không bị ảnh hưởng.
5. **Given** một IP đã sai tổng cộng 20 lần (rải trên nhiều tài khoản) trong cửa sổ, **When** thử đăng nhập bất kỳ tài khoản nào từ IP đó, **Then** bị từ chối với lỗi "quá nhiều lần thử".
6. **Given** bị khóa, **When** nhận phản hồi, **Then** phản hồi theo quy ước lỗi chung (mã `too_many_requests`, thông báo tiếng Việt) và cho biết số giây phải chờ.

### Trường hợp biên

- Tài khoản không tồn tại vẫn bị đếm như tài khoản có thật (không để lộ tài khoản nào tồn tại qua hành vi khóa).
- Tên đăng nhập khác chữ hoa/thường hoặc có khoảng trắng được chuẩn hóa trước khi đếm, nên không lách được bằng cách đổi cách gõ.
- Dữ liệu gửi lên sai định dạng (thiếu trường) không bị tính là một lần sai.
- Tài khoản `active = false` nhập đúng mật khẩu vẫn tính là một lần đăng nhập thất bại.
- Bộ đếm có thời hạn: lần sai cũ hơn cửa sổ thời gian không còn được tính.

## Yêu cầu chức năng

- **FR-001**: Hệ thống PHẢI đếm số lần đăng nhập thất bại theo cặp (tên đăng nhập đã chuẩn hóa, IP) và theo IP, trong cửa sổ 15 phút.
- **FR-002**: Hệ thống PHẢI khóa đăng nhập của cặp tài khoản + IP khi đã dùng hết 5 lần thất bại, và khóa IP khi đã dùng hết 20 lần thất bại. Lượt thử được trả lại dần đều theo thời gian (cặp: 1 lượt mỗi 3 phút; IP: 1 lượt mỗi 45 giây), nên trung bình không quá 5 / 20 lần sai mỗi 15 phút; khóa tự mở khi có lại lượt.
- **FR-003**: Khi đang bị khóa, hệ thống PHẢI từ chối mọi lần thử đăng nhập của phía bị khóa mà không kiểm tra mật khẩu, kể cả khi mật khẩu đúng.
- **FR-004**: Phản hồi khi bị khóa PHẢI theo quy ước lỗi JSON đã chốt (mã `too_many_requests`, HTTP 429, thông báo tiếng Việt) và cho biết số giây còn phải chờ.
- **FR-005**: Đăng nhập thành công PHẢI xóa bộ đếm của cặp tài khoản + IP đó (không xóa bộ đếm theo IP).
- **FR-006**: Hành vi khóa PHẢI giống nhau cho tài khoản có thật và không có thật.
- **FR-007**: Có kiểm thử tự động bao phủ các kịch bản chấp nhận 1–6.

## Tiêu chí thành công

- **SC-001**: Một kẻ dò từ một IP thử liên tục được tối đa 5 mật khẩu cho một tài khoản (20 mật khẩu tổng cộng) rồi bị chặn; về lâu dài trung bình không quá 5 (20) lần mỗi 15 phút.
- **SC-002**: 100% kịch bản chấp nhận có kiểm thử tự động và đều qua.
- **SC-003**: Người dùng thật gõ sai 1–4 lần rồi gõ đúng vẫn đăng nhập được ngay, không phải chờ.
- **SC-004**: Người dùng bị khóa biết rõ phải chờ bao lâu.

## Giả định

- Ngưỡng (5 lần / cặp, 20 lần / IP) và cửa sổ 15 phút là mặc định hợp lý theo thông lệ (docs chưa chốt con số); chỉnh được trong cấu hình, không cần giao diện quản trị.
- Bộ đếm lưu tạm phía server, mất khi khởi động lại server là chấp nhận được ở quy mô chuỗi quán.
- IP lấy theo cách hệ thống hiện xác định IP người gọi (kết nối hoặc header proxy tin cậy).
- Không thay đổi cấu trúc cơ sở dữ liệu nghiệp vụ; không khóa vĩnh viễn tài khoản.

## Ngoài phạm vi

- Khóa vĩnh viễn tài khoản, mở khóa thủ công bởi Owner/Manager.
- Captcha, xác thực 2 bước, thông báo email/SMS khi bị dò.
- Rate limit cho gửi đơn / gọi nhân viên của khách (hạng mục khác).
- Hiển thị thông báo khóa trên màn hình đăng nhập (FE).

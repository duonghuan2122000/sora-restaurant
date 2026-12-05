# Đặc tả tính năng: Khóa/mở tài khoản, đặt lại mật khẩu

**Mã PBI**: A-09
**Hạng mục lộ trình**: A-09
**Ngày tạo**: 2026-12-05
**Trạng thái**: Sẵn sàng lập kế hoạch

## Mô tả tổng quan

Owner và Manager cần khóa tài khoản nhân viên khi họ nghỉ việc/tạm nghỉ, mở khóa lại khi cần, và đặt lại mật khẩu khi nhân viên quên. Khóa thay cho xóa tài khoản (A-07 không có xóa). Phạm vi thao tác giống A-07: Owner với mọi nhân viên, Manager chỉ với người thuộc chi nhánh mình. Mọi thao tác được ghi nhật ký.

## Kịch bản & luồng người dùng

### Luồng chính

1. Owner/Manager khóa một tài khoản nhân viên: người đó không đăng nhập được nữa và phiên đang đăng nhập không còn dùng được.
2. Owner/Manager mở khóa: người đó đăng nhập lại bình thường.
3. Owner/Manager đặt lại mật khẩu: nhập mật khẩu mới cho nhân viên; nhân viên đăng nhập bằng mật khẩu mới, mật khẩu cũ không còn dùng được.
4. Mỗi thao tác được ghi nhật ký (ai, hành động, trước/sau; không có mật khẩu).

### Kịch bản chấp nhận

1. **Given** nhân viên đang hoạt động **When** Owner khóa **Then** 200, trạng thái hoạt động = false; nhân viên đăng nhập bị từ chối; phiên cũ không còn dùng được.
2. **Given** nhân viên đã bị khóa **When** Owner mở khóa **Then** 200, đăng nhập lại được.
3. **Given** Manager A **When** khóa/mở khóa/đặt lại mật khẩu staff thuộc chi nhánh A **Then** thành công.
4. **Given** Manager A **When** thao tác trên người không thuộc chi nhánh mình (hoặc không tồn tại) **Then** 403 `forbidden`.
5. **Given** Manager **When** thao tác trên Manager khác hoặc Owner **Then** 403 `forbidden`.
6. **Given** Owner **When** đặt lại mật khẩu hợp lệ (>= 8 ký tự) cho nhân viên **Then** 200; đăng nhập được bằng mật khẩu mới, mật khẩu cũ bị từ chối; phiên cũ của người đó bị thu hồi.
7. **Given** mật khẩu mới thiếu hoặc ngắn hơn 8 ký tự **When** đặt lại **Then** 422 `validation_failed` kèm lỗi theo trường.
8. **Given** người gọi tự khóa chính mình **Then** 403 `forbidden`.
9. **Given** Staff, Kitchen **When** gọi **Then** 403; chưa đăng nhập **Then** 401 `unauthenticated`.
10. **Given** Owner thao tác trên id không tồn tại **Then** 404 `not_found`.

### Trường hợp biên

- Khóa người đã khóa hoặc mở khóa người đang hoạt động: vẫn thành công (idempotent), trạng thái đúng như yêu cầu.
- Tài khoản Owner không khóa/đặt lại mật khẩu được qua chức năng này (403), kể cả Owner tự thao tác.
- Mật khẩu không bao giờ xuất hiện trong dữ liệu trả về hay nhật ký.
- Đặt lại mật khẩu cho tài khoản đang bị khóa được phép; tài khoản vẫn khóa.

## Yêu cầu chức năng

- **FR-001**: Hệ thống PHẢI cho Owner và Manager khóa và mở khóa tài khoản nhân viên; vai trò khác bị từ chối.
- **FR-002**: Tài khoản bị khóa PHẢI không đăng nhập được và mọi phiên đang đăng nhập của họ PHẢI bị thu hồi.
- **FR-003**: Hệ thống PHẢI cho Owner và Manager đặt lại mật khẩu nhân viên bằng mật khẩu mới do người thao tác nhập (tối thiểu 8 ký tự); sau đó mật khẩu cũ không dùng được và phiên đang đăng nhập của người đó bị thu hồi.
- **FR-004**: Phạm vi: Owner thao tác mọi nhân viên (manager/staff/kitchen); Manager chỉ staff/kitchen thuộc ít nhất một chi nhánh của mình. Ngoài phạm vi → 403.
- **FR-005**: Không ai khóa/đặt lại mật khẩu tài khoản Owner qua chức năng này, và không ai tự khóa chính mình.
- **FR-006**: Mỗi thao tác khóa, mở khóa, đặt lại mật khẩu PHẢI ghi nhật ký (ai, hành động, trạng thái trước/sau; không chứa mật khẩu).
- **FR-007**: Phản hồi thành công trả thông tin nhân viên theo dạng A-07 (không có mật khẩu).
- **FR-008**: Lỗi theo quy ước chung: 401 `unauthenticated`, 403 `forbidden`, 404 `not_found`, 422 `validation_failed`.

## Tiêu chí thành công

- **SC-001**: 100% kịch bản chấp nhận trong bộ kiểm thử cho kết quả đúng.
- **SC-002**: Sau khi khóa, nhân viên không thể đăng nhập hay dùng phiên cũ trong mọi kiểm thử.
- **SC-003**: Mọi thao tác đều có đúng một bản ghi nhật ký, không bản ghi nào chứa mật khẩu.
- **SC-004**: Manager không bao giờ tác động được lên người ngoài chi nhánh mình; các kiểm thử đã có vẫn qua.

## Thực thể chính

- **Người dùng (users)**: trạng thái hoạt động, mật khẩu (băm). Không đổi cấu trúc dữ liệu.
- **Nhật ký (audit_logs)**: bản ghi hành động khóa/mở khóa/đặt lại mật khẩu.

## Giả định

- Quyết định tự chọn: đặt lại mật khẩu bằng mật khẩu do người thao tác nhập (không sinh ngẫu nhiên, không gửi email/SMS vì chưa có kênh gửi).
- Quyết định tự chọn: Manager được khóa/mở/đặt lại mật khẩu staff/kitchen thuộc chi nhánh mình, không đụng Manager khác (cùng giới hạn an toàn như A-07).
- Quyết định tự chọn: khóa và đặt lại mật khẩu thu hồi các phiên đăng nhập hiện có.
- Nhật ký không gắn chi nhánh cụ thể khi thao tác thuộc tài khoản nhiều chi nhánh, theo cách A-07 đã làm.

## Ngoài phạm vi

- Màn hình khóa/đặt lại mật khẩu (A-10); tự đổi mật khẩu/quên mật khẩu bởi chính người dùng.
- Gửi mật khẩu qua email/SMS; xóa tài khoản.

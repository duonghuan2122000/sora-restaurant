# Đặc tả tính năng: Danh sách / tạo / sửa nhân viên

**Mã PBI**: A-07
**Hạng mục lộ trình**: A-07
**Ngày tạo**: 2026-12-05
**Trạng thái**: Sẵn sàng lập kế hoạch

## Mô tả tổng quan

Owner và Manager cần quản lý tài khoản nhân viên (Manager, Staff, Kitchen) của chuỗi: xem danh sách, tạo tài khoản mới kèm chi nhánh được giao, và sửa thông tin. Owner thấy mọi người; Manager chỉ thấy và thao tác trên người thuộc chi nhánh mình được giao (`docs/nghiep-vu.md` mục 2: Manager có quyền "nhân viên chi nhánh"). Khóa/mở tài khoản và đặt lại mật khẩu thuộc A-09; quy tắc chi tiết cho Manager và trạm bếp thuộc A-08.

## Kịch bản & luồng người dùng

### Luồng chính

1. Owner/Manager xem danh sách nhân viên, lọc theo vai trò, chi nhánh, trạng thái hoạt động, tìm theo tên/email/số điện thoại.
2. Owner/Manager tạo nhân viên mới: tên, email và/hoặc số điện thoại, mật khẩu khởi tạo, vai trò, danh sách chi nhánh được giao. Nhân viên đăng nhập được ngay bằng thông tin này.
3. Owner/Manager sửa thông tin nhân viên: tên, email, số điện thoại, chi nhánh được giao; Owner còn đổi được vai trò.
4. Mọi lần tạo/sửa được ghi nhật ký.

### Kịch bản chấp nhận

1. **Given** có 2 chi nhánh A, B và nhân viên ở cả hai **When** Owner xem danh sách **Then** thấy tất cả nhân viên của cả hai chi nhánh (không gồm chính Owner).
2. **Given** Manager được giao chi nhánh A **When** xem danh sách **Then** chỉ thấy người được giao A; người chỉ ở B không xuất hiện.
3. **Given** Manager A **When** lọc theo chi nhánh B **Then** 403 `forbidden`.
4. **Given** danh sách nhiều người **When** lọc theo vai trò / chi nhánh / trạng thái / từ khóa **Then** chỉ trả đúng các dòng khớp, có phân trang.
5. **Given** Owner **When** tạo nhân viên hợp lệ (vai trò staff, chi nhánh A) **Then** 201, trả thông tin kèm chi nhánh; nhân viên đăng nhập được bằng email/số điện thoại và mật khẩu đã đặt.
6. **Given** dữ liệu sai (thiếu tên, không có email lẫn số điện thoại, mật khẩu ngắn, vai trò lạ, chi nhánh không tồn tại, thiếu chi nhánh) **When** tạo **Then** 422 `validation_failed` kèm lỗi theo trường.
7. **Given** email/số điện thoại đã dùng **When** tạo hoặc sửa thành giá trị đó **Then** 422 `validation_failed`.
8. **Given** Manager A **When** tạo nhân viên vai trò staff/kitchen ở chi nhánh A **Then** thành công; tạo vai trò manager, hoặc giao chi nhánh ngoài phạm vi **Then** 403 `forbidden`.
9. **Given** Owner **When** sửa tên, liên hệ, chi nhánh, vai trò của một nhân viên **Then** 200 và dữ liệu mới được lưu; thông tin không gửi lên giữ nguyên.
10. **Given** Manager A **When** sửa nhân viên thuộc A **Then** thành công (không đổi được vai trò); sửa người không thuộc chi nhánh mình **Then** 403.
11. **Given** Staff, Kitchen hoặc chưa đăng nhập **When** gọi bất kỳ chức năng nào **Then** 403 `forbidden` / 401 `unauthenticated`.

### Trường hợp biên

- Không tìm thấy nhân viên cần sửa (Owner) → 404; Manager sửa người ngoài phạm vi hoặc không tồn tại → 403 (không lộ thông tin).
- Tài khoản có vai trò Owner không sửa được qua chức năng này → 403 (kể cả Owner tự sửa).
- Sửa nhân viên mà giữ nguyên email/số điện thoại của chính họ không bị coi là trùng.
- Manager sửa danh sách chi nhánh của một người đang được giao thêm chi nhánh khác ngoài phạm vi của Manager: chỉ thay đổi phần thuộc phạm vi Manager, phần ngoài giữ nguyên.
- Mật khẩu không bao giờ xuất hiện trong dữ liệu trả về.

## Yêu cầu chức năng

- **FR-001**: Hệ thống PHẢI cho Owner và Manager xem danh sách nhân viên có phân trang; vai trò khác bị từ chối.
- **FR-002**: Danh sách của Owner PHẢI gồm mọi nhân viên (Manager/Staff/Kitchen); danh sách của Manager PHẢI chỉ gồm người được giao ít nhất một chi nhánh của Manager và không gồm Owner.
- **FR-003**: Danh sách PHẢI lọc được theo vai trò, chi nhánh, trạng thái hoạt động và từ khóa (tên/email/số điện thoại); Manager lọc chi nhánh ngoài phạm vi bị 403.
- **FR-004**: Mỗi dòng PHẢI có mã, tên, email, số điện thoại, vai trò, trạng thái hoạt động và các chi nhánh được giao (mã, tên, trạm); không có mật khẩu.
- **FR-005**: Hệ thống PHẢI cho tạo nhân viên với tên, email và/hoặc số điện thoại (ít nhất một), mật khẩu khởi tạo (tối thiểu 8 ký tự), vai trò manager/staff/kitchen và ít nhất một chi nhánh; tài khoản mới ở trạng thái hoạt động.
- **FR-006**: Email và số điện thoại PHẢI duy nhất toàn hệ thống; email lưu chữ thường, số điện thoại bỏ khoảng trắng — khớp cách đăng nhập tra cứu.
- **FR-007**: Manager chỉ được tạo vai trò staff/kitchen và chỉ giao chi nhánh nằm trong phạm vi của mình; vi phạm → 403 `forbidden`.
- **FR-008**: Hệ thống PHẢI cho sửa tên, email, số điện thoại, danh sách chi nhánh của một nhân viên; trường không gửi thì giữ nguyên, nhưng sau khi sửa vẫn phải còn ít nhất một cách đăng nhập (email hoặc số điện thoại) và ít nhất một chi nhánh.
- **FR-009**: Chỉ Owner được đổi vai trò (sang manager/staff/kitchen). Manager chỉ sửa được người thuộc phạm vi chi nhánh của mình và không phải Owner.
- **FR-010**: Chức năng sửa KHÔNG thay đổi trạng thái hoạt động hay mật khẩu (thuộc A-09).
- **FR-011**: Mỗi lần tạo/sửa PHẢI ghi nhật ký (ai, hành động, giá trị trước/sau; không có mật khẩu).
- **FR-012**: Lỗi theo quy ước chung: 401 `unauthenticated`, 403 `forbidden`, 404 `not_found`, 422 `validation_failed` kèm lỗi theo trường.

## Tiêu chí thành công

- **SC-001**: 100% kịch bản chấp nhận trong bộ kiểm thử cho kết quả đúng.
- **SC-002**: Nhân viên vừa được tạo đăng nhập thành công ngay lần đầu bằng thông tin được cấp.
- **SC-003**: Manager không bao giờ nhìn thấy hay thay đổi người ngoài chi nhánh mình trong mọi kịch bản kiểm thử.
- **SC-004**: Mọi kiểm thử đã có trước đó vẫn qua.

## Thực thể chính

- **Người dùng (users)**: tên, email, số điện thoại, mật khẩu (băm), vai trò, hoạt động.
- **Chi nhánh được giao (user_branches)**: người dùng – chi nhánh – trạm. Không thay đổi cấu trúc dữ liệu.

## Giả định

- Quyết định tự chọn: tài khoản Owner không tạo qua chức năng này (Owner là chủ chuỗi, tạo bằng seeder/triển khai); vai trò tạo được: manager, staff, kitchen.
- Quyết định tự chọn: Manager được tạo/sửa ngay trong A-07 nhưng bị giới hạn an toàn tối thiểu (chỉ staff/kitchen, chỉ chi nhánh của mình) để không mở lỗ hổng leo quyền; A-08 bổ sung bộ test đầy đủ cho các trường hợp bị chặn và gán trạm bếp.
- Staff/Kitchen có thể được giao nhiều chi nhánh (đăng nhập chọn chi nhánh làm việc, A-06); trạm bếp để trống, A-08 gán.
- Phân trang theo trang + số dòng mỗi trang (mặc định 20, tối đa 100).

## Ngoài phạm vi

- Khóa/mở tài khoản, đặt lại mật khẩu (A-09); gán trạm bếp và bộ kiểm thử đầy đủ quy tắc Manager (A-08).
- Màn hình danh sách/tạo/sửa nhân viên (A-10).
- Xóa tài khoản (dùng khóa tài khoản ở A-09).

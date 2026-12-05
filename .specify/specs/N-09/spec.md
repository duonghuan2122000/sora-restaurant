# Đặc tả tính năng: Lưu trữ người dùng và phân công chi nhánh

**Mã PBI**: N-09
**Hạng mục lộ trình**: N-09
**Ngày tạo**: 2026-12-05
**Trạng thái**: Sẵn sàng lập kế hoạch

## Mô tả tổng quan

Hệ thống cần nơi lưu tài khoản nội bộ (chủ chuỗi, quản lý, nhân viên, bếp) kèm vai trò và trạng thái hoạt động, cùng nơi lưu việc mỗi người được giao làm ở chi nhánh nào (và trạm chế biến nào với vai trò bếp). Bảng người dùng hiện chỉ là bản tối thiểu của bước thử nghiệm xác thực; hạng mục này mở rộng nó cho đúng mục 8 của `docs/nghiep-vu.md`. Chưa có API hay màn hình.

## Kịch bản & luồng người dùng

### Luồng chính

Lập trình viên chạy cập nhật cấu trúc dữ liệu: bảng người dùng có thêm vai trò, số điện thoại, cờ hoạt động; xuất hiện bảng phân công người dùng - chi nhánh. Các hạng mục sau (đăng nhập, quản lý tài khoản, seeder) dùng nền này.

### Kịch bản chấp nhận

1. **Given** cơ sở dữ liệu sạch **When** chạy cập nhật cấu trúc **Then** bảng người dùng có tên, số điện thoại, email, mật khẩu đã băm, vai trò, hoạt động; bảng phân công có user, chi nhánh, trạm chế biến.
2. **Given** tạo người dùng chỉ với tên, email, mật khẩu **When** đọc lại **Then** vai trò là giá trị mặc định và `active` = true.
3. **Given** đã có người dùng với số điện thoại X **When** thêm người khác cùng số X **Then** bị từ chối; tương tự với email.
4. **Given** hai người dùng cùng để trống số điện thoại (hoặc email) **When** lưu **Then** được chấp nhận.
5. **Given** vai trò ngoài `owner`/`manager`/`staff`/`kitchen` **When** lưu **Then** bị từ chối.
6. **Given** một người được giao hai chi nhánh **When** lưu **Then** được phép; giao cùng một chi nhánh hai lần bị từ chối.
7. **Given** xóa người dùng hoặc chi nhánh đã có phân công **When** thực hiện **Then** phân công đi kèm bị xóa theo.
8. **Given** cập nhật đã chạy **When** hoàn tác rồi chạy lại **Then** thành công; đăng nhập thử nghiệm hiện có vẫn chạy.

### Trường hợp biên

- Người dùng phải có ít nhất số điện thoại hoặc email; việc bắt buộc này do tầng nghiệp vụ kiểm tra, cơ sở dữ liệu cho phép cả hai trống.
- Owner không cần phân công chi nhánh; việc này do tầng nghiệp vụ bảo đảm.
- Trạm chế biến cho phép trống; danh mục giá trị trạm do hạng mục menu/bếp quy định nên ở đây lưu chuỗi tự do.

## Yêu cầu chức năng

- **FR-001**: Bảng người dùng PHẢI có tên, số điện thoại, email, mật khẩu băm, vai trò, hoạt động.
- **FR-002**: Vai trò PHẢI chỉ nhận `owner`, `manager`, `staff`, `kitchen`.
- **FR-003**: Số điện thoại và email PHẢI duy nhất khi có giá trị, và PHẢI cho phép để trống.
- **FR-004**: `active` PHẢI mặc định true; vai trò PHẢI có mặc định quyền thấp (`staff`) để dữ liệu thử nghiệm cũ vẫn tạo được.
- **FR-005**: Bảng phân công PHẢI có user, chi nhánh, trạm chế biến (trống được); cặp (user, chi nhánh) PHẢI duy nhất.
- **FR-006**: Phân công PHẢI gắn khóa ngoại tới người dùng và chi nhánh, xóa kèm theo.
- **FR-007**: Cập nhật PHẢI hoàn tác và chạy lại được, không làm hỏng luồng đăng nhập thử nghiệm hiện có.
- **FR-008**: Không có cột tenant.

## Tiêu chí thành công

- **SC-001**: 100% cột của hai bảng ở mục 8 tồn tại, đối chiếu từng cột.
- **SC-002**: Trùng số điện thoại hoặc email bị từ chối trong 100% lần thử; nhiều giá trị trống được chấp nhận.
- **SC-003**: Vai trò không hợp lệ và phân công trùng bị từ chối trong 100% lần thử.
- **SC-004**: Toàn bộ kiểm thử tự động (cũ và mới) qua trên cơ sở dữ liệu sạch.

## Thực thể chính

- **Người dùng**: tên, số điện thoại, email, mật khẩu băm, vai trò, hoạt động.
- **Phân công chi nhánh**: người dùng, chi nhánh, trạm chế biến.

## Giả định

- Cột mật khẩu giữ tên `password` hiện có (khung xác thực đang dùng); nội dung vẫn là băm (mục 8 gọi `password_hash`).
- Cột `remember_token` của bản thử nghiệm giữ nguyên để không phá luồng đăng nhập hiện có.
- Mặc định vai trò khi không chỉ định là `staff`.
- Cột thời gian tạo/sửa theo quy ước chung.

## Ngoài phạm vi

- API/màn hình đăng nhập và quản lý tài khoản (A-01…), seeder (N-11), nhật ký (N-10).
- Quy tắc nghiệp vụ "có phone hoặc email", "manager ≥ 1 chi nhánh".

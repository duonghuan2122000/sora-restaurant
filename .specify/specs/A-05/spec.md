# Đặc tả tính năng: Kiểm chi nhánh được giao

**Mã PBI**: A-05
**Hạng mục lộ trình**: A-05
**Ngày tạo**: 2026-12-05
**Trạng thái**: Sẵn sàng lập kế hoạch

## Mô tả tổng quan

Owner làm việc trên mọi chi nhánh; Manager, Staff, Kitchen chỉ được thao tác trên chi nhánh được giao (`docs/nghiep-vu.md` mục 2 và mục dữ liệu: "mọi truy vấn của Manager, Staff, Kitchen lọc theo chi nhánh được giao"). Hạng mục này tạo một cơ chế chung để **kiểm người dùng có được giao chi nhánh đang truy cập hay không**, dùng chung cho các hạng mục sau (C, D, E, S, K, RT, P…), cùng một điểm truy cập nhỏ để xác nhận chi nhánh làm việc.

## Kịch bản & luồng người dùng

### Luồng chính

1. Người phát triển khai báo một nhóm chức năng gắn với một chi nhánh (chi nhánh nằm trong đường dẫn).
2. **Given** người dùng được giao chi nhánh đó (hoặc là Owner) **When** gọi chức năng **Then** chức năng chạy bình thường.
3. **Given** người dùng không được giao chi nhánh đó **When** gọi chức năng **Then** bị từ chối 403 `forbidden` kèm thông báo tiếng Việt, chức năng không chạy, dữ liệu chi nhánh khác không lộ ra.
4. Với danh sách dữ liệu nhiều chi nhánh, cơ chế cho biết phạm vi chi nhánh người dùng được xem (Owner: tất cả; người khác: các chi nhánh được giao) để lọc.

### Kịch bản chấp nhận

1. **Given** Staff được giao chi nhánh A **When** đọc thông tin chi nhánh làm việc A **Then** thành công, trả về chi nhánh A.
2. **Given** Staff được giao chi nhánh A **When** đọc thông tin chi nhánh B **Then** 403 `forbidden`.
3. **Given** Manager được giao A và B **When** đọc A hoặc B **Then** thành công; đọc C **Then** 403.
4. **Given** Owner không có dòng giao chi nhánh nào **When** đọc bất kỳ chi nhánh có thật **Then** thành công.
5. **Given** chưa đăng nhập **When** gọi **Then** 401 `unauthenticated`.
6. **Given** Kitchen được giao A với trạm "bar" **When** đọc A **Then** kết quả có trạm "bar".

### Trường hợp biên

- Chi nhánh không tồn tại: Owner nhận 404 `not_found`; người khác nhận 403 (không tiết lộ chi nhánh có tồn tại hay không).
- Mã chi nhánh trong đường dẫn không phải số → 404.
- Người dùng không phải Owner và không được giao chi nhánh nào → mọi chi nhánh đều 403; phạm vi xem rỗng.
- Bị gỡ giao chi nhánh khi còn phiên → yêu cầu kế tiếp bị 403 ngay (kiểm mỗi lần gọi, không lưu tạm).
- Vai trò lạ không thuộc 4 vai trò → không bao giờ được coi là Owner; chỉ dựa trên chi nhánh được giao.

## Yêu cầu chức năng

- **FR-001**: Hệ thống PHẢI cung cấp cách kiểm một người dùng có quyền trên một chi nhánh: Owner có quyền trên mọi chi nhánh; vai trò khác chỉ trên chi nhánh được giao.
- **FR-002**: Hệ thống PHẢI cho phép khai báo kiểm chi nhánh cho một nhóm đường dẫn có tham số chi nhánh bằng 1 dòng khai báo, kết hợp được với khai báo vai trò (A-04).
- **FR-003**: Hệ thống PHẢI trả 403 `forbidden`, thông báo "Bạn không được giao chi nhánh này.", khi người dùng không được giao, và không chạy chức năng.
- **FR-004**: Hệ thống PHẢI trả 404 cho Owner khi chi nhánh không tồn tại, và 403 cho vai trò khác.
- **FR-005**: Hệ thống PHẢI cung cấp phạm vi chi nhánh được xem của người dùng (tất cả / danh sách chi nhánh) để các chức năng danh sách lọc theo.
- **FR-006**: Hệ thống PHẢI có chức năng đọc thông tin chi nhánh làm việc (id, mã, tên, trạm của người dùng tại chi nhánh đó) cho mọi vai trò nội bộ, có áp dụng kiểm chi nhánh.

## Tiêu chí thành công

- **SC-001**: 100% kịch bản chấp nhận trong bộ kiểm thử cho kết quả đúng (cho phép / 403 / 404 / 401).
- **SC-002**: Thêm kiểm chi nhánh cho một nhóm chức năng mới chỉ cần 1 dòng khai báo.
- **SC-003**: Mọi kiểm thử đã có trước đó vẫn qua.

## Thực thể chính

- **Người dùng (users)**: `role`, `active`.
- **Chi nhánh được giao (user_branches)**: người dùng – chi nhánh – trạm. Không thay đổi cấu trúc dữ liệu.

## Giả định

- Owner có quyền trên mọi chi nhánh, không cần dòng giao (bảng phân quyền: "Mọi chi nhánh").
- Chi nhánh tạm ngưng/đã đóng vẫn kiểm theo việc giao; chặn thao tác theo trạng thái chi nhánh là việc của từng chức năng.
- Chức năng đọc chi nhánh làm việc là điểm truy cập nhỏ nhất để dùng và kiểm thử cơ chế, đồng thời phục vụ A-06 (chọn chi nhánh làm việc).

## Ngoài phạm vi

- Ghi nhớ chi nhánh làm việc đang chọn trong phiên, giao diện chọn chi nhánh (A-06).
- Kiểm trạm bếp (A-08), ủy quyền kênh realtime (RT-01).
- API quản lý chi nhánh/nhân viên (B-03, A-07).

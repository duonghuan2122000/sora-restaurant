# Đặc tả tính năng: Ủy quyền kênh realtime theo chi nhánh

**Mã PBI**: RT-01
**Hạng mục lộ trình**: RT-01
**Ngày tạo**: 2026-12-06
**Trạng thái**: Sẵn sàng lập kế hoạch

## Mô tả tổng quan

Màn nhân viên và màn bếp cần nghe sự kiện realtime riêng của chi nhánh mình (lượt gọi mới, món đã xác nhận/hủy...). Hệ thống phải cấp quyền nghe hai kênh riêng tư `branch.{id}.service` và `branch.{id}.kitchen` đúng người, đúng vai trò, đúng chi nhánh được giao — thay cho kênh thử tạm của N-05.

## Kịch bản & luồng người dùng

### Luồng chính

Nhân viên/bếp đã đăng nhập mở màn làm việc của chi nhánh mình; trang đăng ký nghe kênh riêng tư tương ứng (`branch.{id}.service` cho Staff, `branch.{id}.kitchen` cho Kitchen); backend kiểm vai trò và chi nhánh được giao qua `POST /broadcasting/auth`, cho phép nếu hợp lệ.

### Kịch bản chấp nhận

1. **Given** Staff đã đăng nhập và được giao chi nhánh `A`, **When** xin quyền nghe `branch.A.service`, **Then** được phép.
2. **Given** Staff đã đăng nhập và được giao chi nhánh `A`, **When** xin quyền nghe `branch.B.service` (chi nhánh khác), **Then** bị từ chối.
3. **Given** Kitchen đã đăng nhập và được giao chi nhánh `A`, **When** xin quyền nghe `branch.A.kitchen`, **Then** được phép.
4. **Given** Staff đã đăng nhập và được giao chi nhánh `A`, **When** xin quyền nghe `branch.A.kitchen` (sai loại kênh cho vai trò của mình), **Then** bị từ chối.
5. **Given** Kitchen đã đăng nhập và được giao chi nhánh `A`, **When** xin quyền nghe `branch.A.service` (sai loại kênh), **Then** bị từ chối.
6. **Given** Owner hoặc Manager được giao chi nhánh `A` (quản lý, không trực tiếp phục vụ/bếp), **When** xin quyền nghe `branch.A.service` hoặc `branch.A.kitchen`, **Then** được phép (cần theo dõi hoạt động chi nhánh mình quản lý).
7. **Given** Manager chỉ được giao chi nhánh `A` (không có `B`), **When** xin quyền nghe `branch.B.service`, **Then** bị từ chối.
8. **Given** người chưa đăng nhập hoặc phiên đã hết hạn, **When** xin quyền nghe bất kỳ kênh `branch.{id}.service`/`branch.{id}.kitchen` nào, **Then** bị từ chối.
9. **Given** chi nhánh `{id}` không tồn tại, **When** bất kỳ vai trò nào xin quyền nghe kênh của chi nhánh đó, **Then** bị từ chối (không lộ chi nhánh có tồn tại hay không, trừ Owner — xem Giả định).

### Trường hợp biên

- `{id}` không phải số nguyên hợp lệ → bị từ chối, không lỗi 500.
- Vai trò hợp lệ nhưng chi nhánh bị khoá/đóng (status khác active) vẫn được phép nghe kênh nếu được giao chi nhánh đó — việc chặn theo trạng thái chi nhánh không thuộc phạm vi ủy quyền kênh này.
- Một người được giao nhiều chi nhánh: được phép trên từng chi nhánh được giao, bị từ chối trên các chi nhánh còn lại.

## Yêu cầu chức năng

- **FR-001**: Hệ thống PHẢI định nghĩa kênh riêng tư `branch.{id}.service` chỉ cho phép người dùng đã đăng nhập, có vai trò Owner/Manager/Staff, và được giao chi nhánh `{id}` (Owner luôn được giao mọi chi nhánh còn tồn tại).
- **FR-002**: Hệ thống PHẢI định nghĩa kênh riêng tư `branch.{id}.kitchen` chỉ cho phép người dùng đã đăng nhập, có vai trò Owner/Manager/Kitchen, và được giao chi nhánh `{id}`.
- **FR-003**: Hệ thống PHẢI từ chối ủy quyền cho người chưa đăng nhập, phiên đã hết hạn, hoặc vai trò không phù hợp với loại kênh.
- **FR-004**: Hệ thống PHẢI từ chối ủy quyền khi người dùng không được giao chi nhánh `{id}` trong đường dẫn kênh, dù vai trò đúng loại kênh.
- **FR-005**: Hệ thống PHẢI dùng lại đúng quy tắc kiểm chi nhánh được giao đã có (A-05) để tránh hai nơi định nghĩa "được giao chi nhánh" khác nhau.
- **FR-006**: Hệ thống PHẢI có bằng chứng kiểm thử tự động cho: được phép đúng vai trò + đúng chi nhánh, bị từ chối sai chi nhánh, bị từ chối sai vai trò, bị từ chối khi chưa đăng nhập.

## Tiêu chí thành công

- **SC-001**: 100% yêu cầu nghe kênh từ người đúng vai trò và đúng chi nhánh được giao đều được cho phép.
- **SC-002**: 100% yêu cầu nghe kênh từ chi nhánh khác, vai trò sai loại kênh, hoặc chưa đăng nhập đều bị từ chối.
- **SC-003**: Hạng mục hoàn thành trong 2 giờ làm việc.

## Giả định

- "Được giao chi nhánh" dùng đúng định nghĩa và dữ liệu của A-05 (`user_branches`, Owner luôn có toàn quyền).
- Owner/Manager cần nghe cả hai loại kênh của chi nhánh mình quản lý để theo dõi hoạt động, dù không trực tiếp phục vụ/làm bếp (không mâu thuẫn với bảng vai trò ở docs/nghiep-vu.md mục 2, vì đây là quyền theo dõi realtime, không phải quyền thao tác nghiệp vụ).
- Không cần phân biệt 404 (chi nhánh không tồn tại) và 403 (không được giao) ở tầng ủy quyền kênh — ủy quyền kênh chỉ trả về được phép (true) hoặc bị từ chối (false), không lộ thêm thông tin, nhất quán với cách Laravel for Rust xử lý ủy quyền kênh riêng tư.
- Kênh thử tạm `spike.private`/`spike.denied` của N-05 vẫn giữ nguyên trong hạng mục này (còn test N-05 dùng); gỡ bỏ khi RT-04/RT-05 thay hẳn bằng sự kiện nghiệp vụ thật.

## Ngoài phạm vi

- Kênh `user.{id}` — thuộc RT-02.
- Composable Echo dùng chung ở frontend, tự nối lại — thuộc RT-03.
- Phát sự kiện nghiệp vụ thật (lượt gọi mới, xác nhận/hủy món) lên hai kênh này — thuộc RT-04, RT-05.
- Chặn gọi món/thao tác theo trạng thái chi nhánh (`status`, `ordering_enabled`) — không thuộc phạm vi ủy quyền kênh.

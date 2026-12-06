# Đặc tả tính năng: Cấu hình vận hành chi nhánh

**Mã PBI**: B-07
**Hạng mục lộ trình**: B-07
**Ngày tạo**: 2026-12-06
**Trạng thái**: Nháp

## Mô tả tổng quan

Cho Owner cấu hình ba thiết lập vận hành của mỗi chi nhánh: cho khách tự gọi món hay chỉ xem menu, tự động xác nhận đơn hay cần nhân viên xác nhận trước, và ngưỡng thời gian (phút) để thẻ đơn trên màn bếp đổi màu cảnh báo. Manager chi nhánh được giao chỉ xem, không sửa.

## Kịch bản & luồng người dùng

### Luồng chính

Given Owner đang xem màn danh sách chi nhánh, when mở hộp thoại cấu hình vận hành của một chi nhánh, then thấy ba lựa chọn hiện tại (cho tự gọi món, tự xác nhận, ngưỡng cảnh báo bếp theo phút); khi lưu thay đổi hợp lệ, hệ thống cập nhật ngay và ghi nhật ký.

### Kịch bản chấp nhận

1. Owner tắt "cho khách tự gọi món" → khách quét QR chỉ xem được menu, không gửi được đơn (hành vi ở lớp API gọi món, nằm ngoài phạm vi hạng mục này; hạng mục này chỉ lưu cấu hình).
2. Owner bật "tự động xác nhận đơn" → đơn gửi lên không cần nhân viên xác nhận trước khi xuống bếp (áp dụng ở hạng mục xử lý đơn, nằm ngoài phạm vi; hạng mục này chỉ lưu cấu hình).
3. Owner đặt ngưỡng cảnh báo bếp = 20 phút và lưu → giá trị mới được trả lại đúng trong `GET /branches/{id}` và `GET /branches/{id}/settings`.
4. Owner nhập ngưỡng cảnh báo không hợp lệ (0, số âm, không phải số, hoặc vượt giới hạn) → lỗi 422 báo đúng trường, giá trị cũ không đổi.
5. Manager mở màn chi nhánh được giao → thấy ba thiết lập ở dạng chỉ đọc, không có nút lưu.
6. Manager hoặc Staff/Kitchen gọi API sửa cấu hình → 403.

### Trường hợp biên

- Chi nhánh mới tạo: giữ mặc định đã có từ B-03 (`ordering_enabled = true`, `auto_confirm = false`), ngưỡng cảnh báo bếp mặc định 15 phút (khớp giá trị đang dùng ở màn bếp theo `docs/nghiep-vu.md` mục 4.3).
- Gửi thiếu một trong ba trường khi `PUT` → coi là lỗi 422 (yêu cầu đủ cả ba trường, tránh hiểu sai trạng thái đang có khi client cũ thiếu trường).

## Yêu cầu chức năng

- **FR-001**: Hệ thống PHẢI lưu ba cấu hình theo từng chi nhánh: `ordering_enabled` (bật/tắt cho khách tự gọi món, đã có từ B-03), `auto_confirm` (tự động xác nhận đơn, đã có từ B-03), và một ngưỡng cảnh báo bếp theo phút (mới, số nguyên dương).
- **FR-002**: Hệ thống PHẢI cho Owner xem và sửa cả ba cấu hình của bất kỳ chi nhánh nào.
- **FR-003**: Hệ thống PHẢI cho Manager xem (không sửa) ba cấu hình của các chi nhánh được giao.
- **FR-004**: Hệ thống PHẢI từ chối Staff/Kitchen và người chưa đăng nhập truy cập cấu hình này (403/401).
- **FR-005**: Hệ thống PHẢI kiểm tra ngưỡng cảnh báo bếp là số nguyên trong khoảng 1–240 phút; giá trị ngoài khoảng hoặc không phải số nguyên bị từ chối với lỗi 422 theo đúng trường.
- **FR-006**: Hệ thống PHẢI ghi nhật ký mỗi lần Owner đổi cấu hình (trước/sau).
- **FR-007**: Màn quản trị chi nhánh PHẢI cho Owner mở hộp thoại sửa ba cấu hình trên, hiện lỗi 422 dưới đúng ô; Manager thấy cùng thông tin ở dạng chỉ đọc.

## Tiêu chí thành công

- **SC-001**: Owner đổi xong một cấu hình chi nhánh và thấy giá trị mới hiển thị lại đúng trong vòng 1 lần tải lại trang, không cần thao tác thêm.
- **SC-002**: 100% yêu cầu sửa cấu hình từ vai trò không phải Owner bị chặn.
- **SC-003**: 100% giá trị ngưỡng cảnh báo không hợp lệ bị từ chối kèm thông báo rõ nguyên nhân.

## Thực thể chính

- **Chi nhánh (branches)**: thêm thuộc tính ngưỡng cảnh báo bếp theo phút, bên cạnh hai thuộc tính đã có `ordering_enabled`, `auto_confirm`.

## Giả định

- Ngưỡng cảnh báo bếp mặc định 15 phút, giới hạn 1–240 phút (đủ rộng cho nhu cầu vận hành, tránh giá trị vô lý như 0 hoặc hàng nghìn phút).
- Việc dùng ngưỡng này để đổi màu thẻ đơn trên màn bếp thuộc hạng mục K-05 (phụ thuộc B-07), không làm trong hạng mục này.
- Việc chặn thực sự khách gọi món khi `ordering_enabled = false` và việc bỏ bước xác nhận khi `auto_confirm = true` thuộc các hạng mục xử lý đơn (làn F/H), không làm trong hạng mục này — B-07 chỉ đảm bảo lưu và quản trị được cấu hình.
- Theo cấu trúc hiện có (B-03/B-06), việc sửa cấu hình chi nhánh dành riêng cho Owner; Manager chỉ xem — giữ nhất quán với giờ mở cửa (B-06).

## Ngoài phạm vi

- Logic chặn gọi món khi tắt `ordering_enabled` (làn F/H).
- Logic bỏ qua xác nhận nhân viên khi `auto_confirm = true` (làn H/S).
- Hiển thị đổi màu thẻ đơn trên màn bếp theo ngưỡng (K-05).

# Đặc tả tính năng: API tạm đóng / mở lại chi nhánh

**Mã PBI**: B-08
**Hạng mục lộ trình**: B-08
**Ngày tạo**: 2026-12-06
**Trạng thái**: Nháp

## Mô tả tổng quan

Cho Owner tạm đóng một chi nhánh (ví dụ sửa chữa, hết nguyên liệu, nghỉ đột xuất) và mở lại khi hoạt động trở lại. Chi nhánh tạm đóng (`status = paused`) đã bị chặn nhận khách mới qua QR (F-02: `branch.status != "active"`); hạng mục này chỉ thêm hai API đổi trạng thái, có chặn theo BR-16 (không cho tạm đóng khi còn phiên bàn đang mở) và ghi nhật ký.

Phạm vi chỉ gồm đúng hạng mục này (API BE), không làm màn hình/nút bấm phía Owner (thuộc B-09, phụ thuộc hạng mục này).

## Kịch bản & luồng người dùng

### Luồng chính

Given Owner đang quản lý một chi nhánh đang hoạt động (`active`) và không còn bàn nào mở phiên, when Owner gọi API tạm đóng, then chi nhánh chuyển sang `paused` và được ghi nhật ký; khi Owner gọi API mở lại, chi nhánh trở lại `active`.

### Kịch bản chấp nhận

1. Chi nhánh `active`, không có `table_sessions` nào `status = open` → gọi tạm đóng thành công, `status` trả về `paused`.
2. Chi nhánh `active` nhưng còn ít nhất một `table_sessions` đang `open` → tạm đóng bị chặn, lỗi 409 theo BR-16, trạng thái không đổi.
3. Chi nhánh `paused` → gọi mở lại thành công, `status` trả về `active`.
4. Chi nhánh đã `paused` mà gọi tạm đóng lần nữa, hoặc chi nhánh `active` mà gọi mở lại → 409 (đã ở đúng trạng thái, không có gì để đổi).
5. Chi nhánh `closed` (đóng vĩnh viễn, ngoài phạm vi vận hành tạm đóng/mở lại) → cả hai API trả 409, không đổi trạng thái.
6. Vai trò khác Owner (Manager/Staff/Kitchen) hoặc chưa đăng nhập gọi hai API này → 403/401.
7. Mỗi lần đổi trạng thái thành công đều có một dòng `audit_logs` mới ghi trước/sau.

### Trường hợp biên

- Chi nhánh không tồn tại → 404 (Owner) theo quy ước `require_branch` hiện có.
- Phiên bàn đang mở ở `table_sessions` được tính theo `branch_id`, không phân biệt bàn nào; chỉ cần còn ít nhất một phiên `open` là chặn.

## Yêu cầu chức năng

- **FR-001**: Hệ thống PHẢI cho Owner tạm đóng một chi nhánh đang `active`, chuyển `status` thành `paused`.
- **FR-002**: Hệ thống PHẢI chặn tạm đóng (409) khi chi nhánh còn `table_sessions` ở trạng thái `open` (BR-16), và khi chi nhánh không ở trạng thái `active` (đã `paused` hoặc `closed`).
- **FR-003**: Hệ thống PHẢI cho Owner mở lại một chi nhánh đang `paused`, chuyển `status` thành `active`.
- **FR-004**: Hệ thống PHẢI chặn mở lại (409) khi chi nhánh không ở trạng thái `paused` (đang `active` hoặc `closed`).
- **FR-005**: Hệ thống PHẢI từ chối Manager/Staff/Kitchen và người chưa đăng nhập gọi hai API trên (403/401).
- **FR-006**: Hệ thống PHẢI ghi nhật ký (`audit_logs`) mỗi lần tạm đóng hoặc mở lại thành công, kèm trạng thái trước/sau.

## Tiêu chí thành công

- **SC-001**: 100% yêu cầu tạm đóng khi còn phiên bàn mở bị chặn với lỗi 409 rõ nguyên nhân, trạng thái chi nhánh không đổi.
- **SC-002**: 100% lượt tạm đóng/mở lại hợp lệ được ghi nhật ký đầy đủ trước/sau.
- **SC-003**: 100% yêu cầu từ vai trò không phải Owner bị chặn.

## Thực thể chính

- **Chi nhánh (branches)**: dùng lại cột `status` đã có (`active` / `paused` / `closed`), không thêm cột mới.

## Giả định

- `status = closed` là đóng vĩnh viễn (ngoài phạm vi vận hành của hạng mục này), nên cả hai API tạm đóng/mở lại đều không áp dụng cho chi nhánh `closed`, tránh đổi nhầm một chi nhánh đã đóng vĩnh viễn thành đang hoạt động.
- Theo cấu trúc hiện có (B-03/B-06/B-07), đổi trạng thái vận hành chi nhánh dành riêng cho Owner; không mở cho Manager để giữ nhất quán.
- Kiểm tra "còn phiên mở" chỉ dựa vào bảng `table_sessions` (F-01) đã có, không cần thêm logic nào ở làn F/H.

## Ngoài phạm vi

- Màn hình/nút bấm phía Owner và trang QR "tạm nghỉ" hiển thị cho khách (B-09).
- Logic chặn khách quét QR khi chi nhánh không `active` (đã có từ F-02, không sửa lại).
- Đóng vĩnh viễn chi nhánh (`status = closed`) — không có trong hạng mục này.

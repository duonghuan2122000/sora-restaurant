# Đặc tả tính năng: Khách tự hủy món Chờ xác nhận

**Mã PBI**: H-08
**Hạng mục lộ trình**: H-08
**Ngày tạo**: 2026-12-19
**Trạng thái**: Sẵn sàng lập kế hoạch

## Mô tả tổng quan

Khách tại bàn tự hủy một món còn ở trạng thái **Chờ xác nhận** ngay trên trang "Đơn của bàn", không cần gọi nhân viên. Từ **Đang làm** trở đi khách không tự hủy được (phải nhờ nhân viên). Theo `docs/nghiep-vu.md` mục 3.6 và mục 6 (sơ đồ trạng thái món).

## Kịch bản & luồng người dùng

### Luồng chính

1. Khách mở trang "Đơn của bàn"; món còn Chờ xác nhận hiện nút **Hủy**.
2. Khách bấm **Hủy** → hệ thống hủy món, ghi lý do "Khách tự hủy" và thời điểm hủy.
3. Trang cập nhật: món chuyển sang **Đã hủy** (gạch ngang, hiện lý do), tổng tham khảo giảm tương ứng.

### Kịch bản chấp nhận

1. **Given** phiên đang mở có món `pending` thuộc phiên, **When** khách gửi yêu cầu hủy món đó bằng token phiên, **Then** 200, món chuyển `cancelled`, `cancel_reason = "Khách tự hủy"`, có `cancelled_at`; tổng tham khảo không còn cộng món này.
2. **Given** món đang `cooking` / `ready` / `served`, **When** khách gửi yêu cầu hủy, **Then** 409 `item_not_cancellable`, dữ liệu món không đổi.
3. **Given** món đã `cancelled`, **When** khách gửi yêu cầu hủy lần nữa, **Then** 409 `item_not_cancellable`.
4. **Given** lượt gọi đã được xác nhận (kể cả tự động xác nhận) dù món còn `pending`, **When** khách gửi yêu cầu hủy, **Then** 409 `item_not_cancellable`.
5. **Given** món thuộc phiên khác hoặc không tồn tại, **When** khách gửi yêu cầu hủy, **Then** 404 `item_not_found` (không lộ dữ liệu phiên khác).
6. **Given** token phiên không tồn tại, **When** gửi yêu cầu hủy, **Then** 404 `invalid_session_token`.
7. **Given** phiên đã đóng, **When** gửi yêu cầu hủy, **Then** 409 `session_closed`.
8. **Given** trang "Đơn của bàn" có món Chờ xác nhận, **Then** mỗi món đó có nút **Hủy**; món từ Đang làm trở đi (hoặc đã hủy) không có nút.
9. **Given** khách bấm **Hủy**, **When** API thành công, **Then** trang tải lại danh sách và tổng mới; **When** API báo lỗi, **Then** trang hiện thông báo lỗi và tải lại trạng thái hiện tại.

### Trường hợp biên

- Hai người cùng bàn hoặc hai tab cùng bấm hủy một món: một yêu cầu thắng, yêu cầu còn lại nhận 409 (khóa dòng trong transaction).
- Nhân viên xác nhận lượt gọi đúng lúc khách bấm hủy: thao tác nào tới trước thắng; nếu xác nhận tới trước, hủy bị từ chối 409.
- Mất mạng khi bấm hủy: hiện thông báo lỗi, tải lại để biết trạng thái thật.

## Yêu cầu chức năng

- **FR-001**: Hệ thống PHẢI cung cấp API để khách hủy một món trong phiên của mình, xác định phiên chỉ qua token phiên (pattern G-01), không nhận id phiên/chi nhánh từ client.
- **FR-002**: Hệ thống PHẢI chỉ cho hủy món có trạng thái `pending` và thuộc lượt gọi còn `pending` của phiên `open`; mọi trường hợp khác PHẢI từ chối bằng mã lỗi rõ ràng như kịch bản chấp nhận.
- **FR-003**: Khi hủy thành công, hệ thống PHẢI ghi `status = cancelled`, `cancel_reason = "Khách tự hủy"`, `cancelled_at`, không gán `cancelled_by` (khách không đăng nhập) và ghi một dòng `audit_logs` để lại dấu vết.
- **FR-004**: Trang "Đơn của bàn" PHẢI hiển thị nút **Hủy** cho mỗi món Chờ xác nhận, gọi API hủy, cập nhật lại danh sách/tổng và hiện lỗi nếu bị từ chối.

## Tiêu chí thành công

- **SC-001**: Khách hủy được món Chờ xác nhận trong tối đa 2 thao tác (bấm Hủy, thấy món chuyển Đã hủy) mà không cần nhân viên.
- **SC-002**: 100% yêu cầu hủy món từ Đang làm trở đi bị từ chối và dữ liệu món không đổi.
- **SC-003**: Sau khi hủy, tổng tham khảo trên trang giảm đúng giá trị món đã hủy.

## Thực thể chính

- **Món trong lượt gọi (`order_items`)**: trạng thái `pending → cancelled`, lý do hủy (`cancel_reason`), thời điểm hủy (`cancelled_at`).
- **Lượt gọi (`order_batches`)**: trạng thái `pending / confirmed` quyết định món còn Chờ xác nhận hay đã xuống bếp.
- **Phiên bàn (`table_sessions`)**: trạng thái `open / closed` và token xác định quyền của khách.

## Giả định

- Lý do hủy ghi cố định "Khách tự hủy" (theo prototype `prototype/index.html`).
- Không cần nhập lý do hay xác nhận hai bước (prototype hủy ngay khi bấm).
- Lượt gọi không đổi trạng thái khi hủy hết món; nhân viên vẫn thấy lượt gọi chờ với các món còn lại (hoặc rỗng) như hiện tại.
- Thông báo thời gian thực (RT-06) và thao tác hủy phía nhân viên (S-05) ngoài phạm vi hạng mục này.

## Ngoài phạm vi

- Hủy món đã xác nhận/đang làm (S-05, S-06; BR-09).
- Thông báo realtime tới màn nhân viên/kho (RT-05, RT-06).
- Hoàn tác món đã hủy.

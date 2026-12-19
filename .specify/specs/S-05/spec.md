# Đặc tả tính năng: API hủy món

**Mã PBI**: S-05
**Hạng mục lộ trình**: S-05
**Ngày tạo**: 2026-12-19
**Trạng thái**: Sẵn sàng lập kế hoạch

## Mô tả tổng quan

Nhân viên phục vụ, Manager hoặc Owner có thể hủy một món trong đơn của bàn khi khách đổi ý hoặc quán không làm được món đó. Món còn Chờ xác nhận thì nhân viên hủy được ngay; món đã chuyển sang Đang làm chỉ Manager/Owner được hủy và bắt buộc nhập lý do (BR-09). Mọi lần hủy đều ghi lại người hủy, lý do (nếu có) và một dòng nhật ký để phục vụ báo cáo hủy món.

## Kịch bản & luồng người dùng

### Luồng chính

1. Nhân viên mở đơn của bàn, chọn một món còn Chờ xác nhận và bấm Hủy → món chuyển sang Đã hủy, không cần lý do; người hủy được ghi lại.
2. Với món đang làm, nhân viên không tự hủy được; Manager hoặc Owner chọn món, nhập lý do (ví dụ "khách đổi ý", "làm sai", "hết nguyên liệu") và xác nhận → món chuyển sang Đã hủy kèm lý do và người hủy.
3. Sau khi hủy, món không còn hiện ở màn bếp, không tính vào tổng tiền phục vụ, và có một dòng nhật ký thao tác.

### Kịch bản chấp nhận

1. **Given** món đang Chờ xác nhận trong phiên mở **When** nhân viên phục vụ hủy món **Then** món chuyển sang Đã hủy, lưu người hủy, thời điểm hủy, không bắt buộc lý do, và có nhật ký `order_item.cancel`.
2. **Given** món đang Chờ xác nhận **When** Manager/Owner hủy kèm lý do **Then** món chuyển sang Đã hủy kèm lý do đã nhập.
3. **Given** món đang làm **When** Manager hoặc Owner hủy kèm lý do **Then** món chuyển sang Đã hủy, lưu lý do và người hủy, có nhật ký.
4. **Given** món đang làm **When** Manager/Owner hủy mà không nhập lý do (hoặc lý do chỉ toàn khoảng trắng) **Then** hệ thống từ chối (lỗi kiểm tra dữ liệu, trường `reason`) và món giữ nguyên trạng thái Đang làm.
5. **Given** món đang làm **When** nhân viên phục vụ (không phải Manager/Owner) gọi hủy **Then** hệ thống từ chối vì không đủ quyền, món giữ nguyên trạng thái Đang làm.
6. **Given** món thuộc chi nhánh khác hoặc không tồn tại **When** gọi hủy **Then** hệ thống báo không tìm thấy, không tiết lộ món của chi nhánh khác.
7. **Given** phiên bàn đã đóng **When** gọi hủy món **Then** hệ thống từ chối (xung đột trạng thái phiên), món giữ nguyên.

### Trường hợp biên

- Món đã ở trạng thái Sẵn sàng, Đã phục vụ hoặc Đã hủy: không hủy được nữa (xung đột trạng thái), không ghi đè người hủy/lý do cũ.
- Lý do dài hơn 500 ký tự bị từ chối ở mọi trường hợp (kể cả món Chờ xác nhận nếu có gửi lý do).
- Bếp/Bar không có quyền gọi API hủy món.
- Hai người cùng hủy một món cùng lúc: chỉ lượt đầu thành công, lượt sau nhận xung đột trạng thái (món đã Đã hủy).
- Hủy món Chờ xác nhận là món cuối cùng của lượt gọi: lượt gọi vẫn còn (rỗng), không tự xóa; hủy cả lượt nằm ngoài phạm vi hạng mục này.

## Yêu cầu chức năng

- **FR-001**: Hệ thống PHẢI cho phép Owner, Manager và Staff hủy một món đang Chờ xác nhận thuộc chi nhánh họ làm việc, không bắt buộc lý do.
- **FR-002**: Hệ thống PHẢI chỉ cho phép Owner và Manager hủy món đang Đang làm; Staff gọi hủy món Đang làm PHẢI bị từ chối.
- **FR-003**: Với món Đang làm, lý do hủy là bắt buộc, không được rỗng/toàn khoảng trắng; lý do tối đa 500 ký tự.
- **FR-004**: Khi hủy thành công, món PHẢI chuyển sang trạng thái Đã hủy, lưu người hủy, thời điểm hủy và lý do (nếu có).
- **FR-005**: Mỗi lần hủy thành công PHẢI ghi một dòng nhật ký thao tác gồm người thực hiện, chi nhánh, món, trạng thái trước và sau.
- **FR-006**: Hệ thống PHẢI từ chối hủy món thuộc phiên đã đóng, món không thuộc chi nhánh đang làm việc, món đã Sẵn sàng/Đã phục vụ/Đã hủy, và không thay đổi dữ liệu khi bị từ chối.
- **FR-007**: Người dùng chỉ được thao tác trên chi nhánh được giao; Owner thao tác được trên mọi chi nhánh.
- **FR-008**: Bếp/Bar (vai trò kitchen) PHẢI bị từ chối gọi API hủy món.

## Tiêu chí thành công

- **SC-001**: Nhân viên hủy được món Chờ xác nhận chỉ với một thao tác, không phải nhập lý do.
- **SC-002**: 100% trường hợp hủy món Đang làm không có lý do hoặc do Staff thực hiện đều bị chặn.
- **SC-003**: 100% lần hủy thành công đều để lại đúng người hủy, thời điểm, lý do và một dòng nhật ký.
- **SC-004**: Món đã hủy không còn xuất hiện trên màn bếp và không bị tính vào tổng tiền phục vụ.

## Thực thể chính

- **Món trong đơn (order_items)**: dòng món trong một lượt gọi; có trạng thái (Chờ xác nhận / Đang làm / Sẵn sàng / Đã phục vụ / Đã hủy), lý do hủy, người hủy, thời điểm hủy.
- **Nhật ký thao tác (audit_logs)**: ai, chi nhánh nào, hành động `order_item.cancel`, đối tượng là món trong đơn, giá trị trước/sau.

## Giả định

- Lý do hủy là văn bản tự do tối đa 500 ký tự; các gợi ý như "khách đổi ý", "làm sai", "hết nguyên liệu" do giao diện (S-06) hiển thị, backend không giới hạn vào danh sách cố định.
- Hủy món ở cấp từng dòng món (không có API hủy cả lượt gọi); món Chờ xác nhận hủy qua cùng cơ chế với món Đang làm.
- Trạng thái Sẵn sàng/Đã phục vụ coi là "đã nấu xong" nên không hủy được qua API này (chỉ Chờ xác nhận và Đang làm mới hủy được, theo sơ đồ trạng thái mục 6 docs/nghiep-vu.md).
- Không cần migration mới: các cột lý do/người hủy/thời điểm hủy đã có trong `order_items` (H-01).

## Ngoài phạm vi

- Giao diện chọn lý do và nút hủy (S-06).
- Khách tự hủy món Chờ xác nhận qua trang khách (H-08).
- Hủy cả lượt gọi hoặc hủy hàng loạt nhiều món một lần.
- Báo cáo hủy món (R-06) và cập nhật thời gian thực trang "Đơn của bàn" (RT).

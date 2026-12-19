# Đặc tả tính năng: Thêm món hộ khách

**Mã PBI**: S-15
**Hạng mục lộ trình**: S-15
**Ngày tạo**: 2026-12-19
**Trạng thái**: Sẵn sàng lập kế hoạch

## Mô tả tổng quan

Nhân viên (Owner/Manager/Staff của chi nhánh) thêm món vào phiên bàn đang mở thay cho khách không dùng điện thoại/không quét QR. Nhân viên dùng lại thực đơn hiệu lực của chi nhánh và cách chọn món/giỏ hàng như màn khách; lượt gọi tạo ra được đánh dấu `source = staff` và đi vào cùng luồng chờ xác nhận/xác nhận như lượt gọi của khách.

## Kịch bản & luồng người dùng

### Luồng chính

- **Given** nhân viên đã đăng nhập, đang làm việc tại một chi nhánh và bàn có phiên đang mở
- **When** nhân viên bấm "Thêm món" ở sơ đồ bàn → chọn món, tùy chọn, ghi chú, số lượng (như khách) → bấm gửi
- **Then** hệ thống kiểm tra lại món/giá/khung giờ theo chi nhánh của bàn, tạo một lượt gọi `source = staff` trong phiên, giỏ được xóa và báo gửi thành công; lượt gọi xuất hiện ở màn "Đơn chờ xác nhận" (nguồn `staff`).

### Kịch bản chấp nhận

1. **Given** phiên `open` thuộc chi nhánh của nhân viên, **When** gửi 1 dòng món hợp lệ, **Then** tạo đúng 1 lượt gọi với `source = staff` và snapshot tên/giá/tùy chọn; trả 201 `{id, status, replayed: false}`.
2. **Given** đã gửi thành công với khóa chống trùng, **When** gửi lại cùng khóa, **Then** trả 200 `replayed: true`, không tạo lượt/món trùng (BR-03).
3. **Given** phiên đã đóng, **When** gửi món, **Then** 409 `session_closed`; phiên không thuộc chi nhánh/không tồn tại → 404; nhân viên không được giao chi nhánh → 403.
4. **Given** món vừa hết / ngoài khung giờ bán / đổi giá / tùy chọn sai, **When** gửi món, **Then** 422 lỗi theo dòng giống luồng khách (BR-01, BR-02, BR-08); giỏ giữ nguyên để nhân viên sửa.
5. **Given** lượt gửi có 0 dòng hoặc quá 50 dòng, **When** gửi, **Then** 422 `invalid_line_count` (BR-17).
6. **Given** tài khoản bếp, **When** gọi thao tác thêm món hộ khách, **Then** 403 `forbidden`.
7. **Given** nhân viên mở màn thêm món từ sơ đồ bàn, **When** thao tác trên giỏ, **Then** thấy tên món, tổng tiền, tăng/giảm/xóa dòng, sửa ghi chú; gửi thành công thì giỏ trống và hiện thông báo đã gửi.

### Trường hợp biên

- Menu tải lỗi hoặc chi nhánh tạm ngưng → hiện thông báo và nút thử lại, không cho gửi.
- Chưa chọn chi nhánh (Owner nhiều chi nhánh) → nhắc chọn chi nhánh ở thanh trên.
- Lượt gọi `staff` chưa xác nhận được sửa/hủy như lượt khách nhờ dùng chung luồng S-03/S-04/S-05.
- Gửi thành công nhưng mạng chập chờn: thử lại cùng khóa không tạo lượt trùng.

## Yêu cầu chức năng

- **FR-001**: Nhân viên PHẢI có thể mở màn thêm món cho một phiên bàn đang mở từ sơ đồ bàn.
- **FR-002**: Hệ thống PHẢI cho chọn món/tùy chọn/ghi chú/số lượng và giỏ hàng giống màn khách, dùng lại menu hiệu lực của chi nhánh.
- **FR-003**: Lượt gọi thêm hộ khách PHẢI được lưu với `source = staff` và gắn vào đúng phiên bàn.
- **FR-004**: Giá, tình trạng hết món, khung giờ bán, tùy chọn PHẢI được kiểm tra lại ở server khi gửi; lỗi báo theo từng dòng.
- **FR-005**: Hệ thống PHẢI chống gửi trùng theo khóa idempotency và giới hạn 50 dòng/lượt.
- **FR-006**: Chỉ Owner/Manager/Staff được giao chi nhánh mới được thêm món hộ khách vào phiên của chi nhánh đó.
- **FR-007**: Sau khi gửi thành công, giỏ phải được xóa; gửi lỗi phải giữ giỏ để sửa.

## Tiêu chí thành công

- **SC-001**: Nhân viên hoàn tất thêm một lượt món hộ khách (từ mở màn tới thấy thông báo thành công) dưới 30 giây.
- **SC-002**: 100% lượt gọi tạo từ màn thêm món hộ khách có `source = staff`.
- **SC-003**: 100% lượt gửi bị chặn đúng khi món hết/ngoài giờ/đổi giá/tùy chọn sai, giống hệt luồng khách.

## Thực thể chính

- **Lượt gọi (order batch)**: thuộc một phiên bàn; có `source` (`guest` hoặc `staff`), trạng thái `pending`/`confirmed`, khóa idempotency.
- **Món trong lượt (order item)**: snapshot tên, giá, tùy chọn, ghi chú, số lượng, trạng thái theo luồng bếp.

## Giả định

- Nhân viên thêm món hộ khách không bị chặn bởi cờ `ordering_enabled` (cờ này dành cho khách tự gọi món); vẫn kiểm tra món hết/khung giờ/giá hiệu lực như khách.
- Dùng lại menu hiệu lực chi nhánh hiện có của màn khách (E-11/D-09) và giỏ hàng của màn khách (F-11/F-12), không tạo menu/giỏ mới.
- Chế độ `auto_confirm` của chi nhánh áp dụng cho lượt hộ khách giống lượt của khách.
- Màn thêm món mở từ nút trên sơ đồ bàn cho bàn đang có phiên.

## Ngoài phạm vi

- Thông báo thời gian thực khi có lượt mới (RT); sửa/hủy lượt gọi sau khi gửi đã có ở S-03/S-04/S-05.
- Ghi nhận riêng nhân viên nào thêm món hộ khách (chỉ phân biệt qua `source = staff`).
- Thêm món cho bàn chưa có phiên (dùng "Mở bàn" của S-14 trước).

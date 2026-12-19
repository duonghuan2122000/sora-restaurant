# Đặc tả tính năng: API "Chờ bưng" + đánh dấu Đã phục vụ

**Mã PBI**: S-10
**Hạng mục lộ trình**: S-10
**Ngày tạo**: 2026-12-19
**Trạng thái**: Sẵn sàng lập kế hoạch

## Mô tả tổng quan

Bếp/Bar bấm xong món (Sẵn sàng), nhân viên phục vụ cần một danh sách "Chờ bưng" gom mọi món Sẵn sàng của chi nhánh để bưng ra bàn, rồi đánh dấu từng món là Đã phục vụ. Tính năng này là API phục vụ màn "Chờ bưng" (S-11), phạm vi BE, 2 giờ, phụ thuộc K-03.

## Kịch bản & luồng người dùng

### Luồng chính

1. Nhân viên phục vụ (Owner/Manager/Staff của chi nhánh) mở màn "Chờ bưng" → nhận danh sách món Sẵn sàng của các phiên đang mở thuộc chi nhánh, món xong trước hiện trước.
2. Nhân viên bưng món ra bàn và bấm "Đã bưng" → món chuyển sang Đã phục vụ, ghi thời điểm phục vụ, biến khỏi danh sách Chờ bưng.

### Kịch bản chấp nhận

1. **Given** chi nhánh có món Sẵn sàng trong phiên mở **When** nhân viên gọi danh sách Chờ bưng **Then** thấy món đó kèm tên bàn, tên món, số lượng, ghi chú, thời điểm Sẵn sàng, sắp theo thời điểm Sẵn sàng tăng dần.
2. **Given** món Sẵn sàng thuộc chi nhánh **When** nhân viên đánh dấu Đã phục vụ **Then** món chuyển sang Đã phục vụ, lưu thời điểm phục vụ và không còn trong danh sách Chờ bưng.
3. **Given** món không ở trạng thái Sẵn sàng (Chờ xác nhận/Đang làm/Đã phục vụ/Đã hủy) **When** đánh dấu Đã phục vụ **Then** hệ thống từ chối (xung đột trạng thái `item_not_ready`), món giữ nguyên.
4. **Given** món thuộc chi nhánh khác hoặc không tồn tại **When** đánh dấu Đã phục vụ **Then** hệ thống báo không tìm thấy, không tiết lộ món chi nhánh khác.
5. **Given** phiên bàn đã đóng **When** đánh dấu Đã phục vụ **Then** hệ thống từ chối (xung đột `session_closed`), món giữ nguyên.
6. **Given** người dùng là Bếp (kitchen) hoặc không được giao chi nhánh **When** gọi một trong hai API **Then** hệ thống từ chối vì không đủ quyền.

### Trường hợp biên

- Hai nhân viên cùng bấm "Đã bưng" một món: chỉ lượt đầu thành công, lượt sau nhận xung đột trạng thái; không ghi đè thời điểm phục vụ.
- Danh sách Chờ bưng chỉ gồm món thuộc phiên đang mở của chi nhánh; món Sẵn sàng của phiên đã đóng không hiện.
- Danh sách rỗng trả mảng rỗng.

## Yêu cầu chức năng

- **FR-001**: Hệ thống PHẢI trả danh sách món Sẵn sàng của các phiên đang mở thuộc chi nhánh đang làm việc, sắp theo thời điểm Sẵn sàng tăng dần (cùng thời điểm thì theo mã món), gồm mã món, mã phiên, tên bàn, tên món, số lượng, ghi chú, thời điểm Sẵn sàng.
- **FR-002**: Hệ thống PHẢI cho phép Owner, Manager và Staff của chi nhánh đánh dấu một món Sẵn sàng là Đã phục vụ, lưu thời điểm phục vụ và trả mã món, trạng thái, thời điểm phục vụ.
- **FR-003**: Hệ thống PHẢI từ chối đánh dấu Đã phục vụ với món không ở trạng thái Sẵn sàng (`item_not_ready`) hoặc thuộc phiên đã đóng (`session_closed`), không thay đổi dữ liệu.
- **FR-004**: Hệ thống PHẢI từ chối món thuộc chi nhánh khác hoặc không tồn tại (không tìm thấy) và chặn vai trò kitchen / người dùng chi nhánh khác.
- **FR-005**: Hai yêu cầu đánh dấu đồng thời trên cùng một món PHẢI chỉ một yêu cầu thành công.

## Tiêu chí thành công

- **SC-001**: 100% món Sẵn sàng của phiên đang mở trong chi nhánh xuất hiện đúng thứ tự cũ trước trên danh sách Chờ bưng.
- **SC-002**: 100% lần đánh dấu Đã phục vụ thành công đều lưu đúng thời điểm phục vụ và làm món biến khỏi danh sách Chờ bưng.
- **SC-003**: Mọi thao tác sai trạng thái, sai phiên, sai chi nhánh hoặc sai vai trò đều bị chặn và không làm thay đổi dữ liệu.

## Thực thể chính

- **Món trong đơn (order_items)**: dòng món trong lượt gọi; trạng thái Sẵn sàng → Đã phục vụ, có thời điểm Sẵn sàng và thời điểm phục vụ.
- **Phiên bàn (table_sessions)**: phiên đang mở của chi nhánh, xác định phạm vi danh sách và điều kiện thao tác.
- **Bàn (tables)**: tên bàn hiển thị trên danh sách Chờ bưng.

## Giả định

- Hợp đồng API bám theo màn "Chờ bưng" (S-11): `GET /branches/{branch}/order-items/ready` và `POST /branches/{branch}/order-items/{id}/serve`; lỗi 409 `item_not_ready` (S-11 đang dùng hợp đồng giả định này).
- Không ghi nhật ký thao tác (audit) cho chuyển trạng thái món sang Đã phục vụ — giống K-03/S-01, danh sách audit trong nghiệp vụ không gồm thao tác này.
- Không realtime (RT-05) và không có UI (S-11).

## Ngoài phạm vi

- Màn hình "Chờ bưng" (S-11), thông báo thời gian thực khi món sẵn sàng (RT-05), báo cáo thời gian phục vụ (R-07).
- Hủy món, hoàn tác trạng thái Đã phục vụ.

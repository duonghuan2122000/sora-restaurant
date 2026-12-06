# Đặc tả tính năng: Lưu lượt gọi món và từng món trong phiên bàn

**Mã PBI**: H-01
**Hạng mục lộ trình**: H-01
**Ngày tạo**: 2026-12-06
**Trạng thái**: Sẵn sàng lập kế hoạch

## Mô tả tổng quan

Mỗi lần khách hoặc nhân viên gọi món trong một phiên bàn phải được lưu thành một "lượt gọi" (order batch) gồm nhiều "món" (order item). Mỗi món ghi lại tên, giá và tùy chọn tại thời điểm gọi, và có mốc thời gian cho từng trạng thái (chờ xác nhận, đang làm, sẵn sàng, đã phục vụ, đã hủy). Hạng mục này chỉ tạo cấu trúc dữ liệu, chưa có API nghiệp vụ.

## Kịch bản & luồng người dùng

### Luồng chính

Khách (hoặc nhân viên) gửi một lượt gọi trong phiên đang mở → hệ thống tạo 1 lượt gọi và N món thuộc lượt đó, mỗi món chụp lại tên, giá, tùy chọn đã chọn, trạng thái ban đầu "chờ xác nhận" và mốc thời gian tạo. Về sau, khi trạng thái món đổi, mốc thời gian tương ứng được ghi lại.

### Kịch bản chấp nhận

1. **Given** một phiên bàn đang mở **When** lưu một lượt gọi gồm 2 món **Then** lượt gọi thuộc đúng phiên, 2 món thuộc đúng lượt, trạng thái "chờ xác nhận", có mốc thời gian tạo.
2. **Given** một lượt gọi đã lưu **When** giá hoặc tên món gốc đổi sau đó **Then** giá và tên trên món đã gọi không đổi (snapshot).
3. **Given** món có tùy chọn đã chọn **When** lưu **Then** tùy chọn và phụ thu được lưu dạng snapshot, không phụ thuộc bảng tùy chọn gốc sau này.
4. **Given** một món **When** chuyển sang "đang làm", "sẵn sàng", "đã phục vụ" hoặc "đã hủy" **Then** mốc thời gian của trạng thái đó được ghi, các mốc trước đó không bị xóa.
5. **Given** cùng một khóa gửi (idempotency key) đã tồn tại **When** lưu lại **Then** hệ thống không tạo lượt gọi thứ hai (ràng buộc unique ở tầng dữ liệu).

### Trường hợp biên

- Món gốc bị xóa mềm (BR-10): dòng món vẫn còn, tên và giá snapshot vẫn đọc được.
- Lượt gọi không có món nào: không được lưu (ràng buộc ở tầng ứng dụng, ngoài phạm vi migration).
- Số tiền âm hoặc số lượng nhỏ hơn 1: không được lưu.

## Yêu cầu chức năng

- **FR-001**: Hệ thống PHẢI lưu mỗi lượt gọi gắn với một phiên bàn, có khóa gửi duy nhất, nguồn (khách/nhân viên), trạng thái, ghi chú và thời điểm tạo.
- **FR-002**: Hệ thống PHẢI lưu mỗi món gắn với một lượt gọi, kèm snapshot tên, đơn giá, tùy chọn (JSON), ghi chú, số lượng và thành tiền dòng.
- **FR-003**: Mỗi món PHẢI có trạng thái thuộc tập: chờ xác nhận, đang làm, sẵn sàng, đã phục vụ, đã hủy.
- **FR-004**: Mỗi món PHẢI có các cột mốc thời gian (nullable) cho: xác nhận, bắt đầu làm, sẵn sàng, đã phục vụ, đã hủy; cột tạo và cập nhật.
- **FR-005**: Đã hủy món PHẢI ghi lý do hủy và người hủy (cột nullable, bắt buộc ở tầng nghiệp vụ sau này).
- **FR-006**: Tiền PHẢI lưu bằng số nguyên VNĐ, không dùng số thực.
- **FR-007**: Một khóa gửi chỉ được xuất hiện một lần trong lượt gọi.
- **FR-008**: Xóa phiên hoặc xóa món gốc KHÔNG được làm mất dòng đơn đã gọi.

## Tiêu chí thành công

- **SC-001**: Sau khi migration chạy, toàn bộ lượt gọi và món đều truy ngược được về phiên bàn và món gốc (nếu còn).
- **SC-002**: Đổi giá hoặc tên món gốc không làm thay đổi bất kỳ dòng món đã lưu nào (kiểm thử được bằng dữ liệu mẫu).
- **SC-003**: Migration lên và xuống (rollback) đều chạy không lỗi trên cơ sở dữ liệu sạch.
- **SC-004**: Mọi cột tiền có kiểu số nguyên.

## Thực thể chính

- **order_batches**: lượt gọi, thuộc một phiên (`table_sessions`); có khóa gửi duy nhất, nguồn, trạng thái, ghi chú, người xác nhận.
- **order_items**: món trong lượt; thuộc một lượt; tham chiếu món gốc (`menu_items`) để truy vết; giữ snapshot tên, giá, tùy chọn; có trạng thái và các mốc thời gian theo trạng thái.

## Giả định

- Quan hệ: `order_batches.session_id` → `table_sessions` (từ F-01 đã có); `order_items.batch_id` → `order_batches`; `order_items.item_id` → `menu_items`. Các khóa ngoại dùng xóa hạn chế (không cascade xóa đơn đã gọi).
- Nguồn dữ liệu theo `docs/nghiep-vu.md` mục 8: `order_batches.source` ∈ {guest, staff}; `order_batches.status` và `order_items.status` dùng giá trị chữ thường có ràng buộc tập giá trị.
- Mốc thời gian theo trạng thái (yêu cầu của hạng mục lộ trình) được lưu thành các cột riêng trên `order_items` (không tạo bảng lịch sử), vì nghiệp vụ hiện chỉ cần mốc đầu tiên đạt được mỗi trạng thái. Đây là quyết định tự chọn, ít đổi phạm vi nhất.
- `order_items.status` bổ sung giá trị "đã hủy" và cột `cancel_reason`, `cancelled_by` đã có trong mô hình dữ liệu.
- Không thêm bảng `order_batches` cho "bàn" trực tiếp; truy vết qua phiên.
- Chưa có API, chưa có logic chuyển trạng thái; đó là H-02 trở đi.

## Ngoài phạm vi

- Hàm kiểm tra và định giá giỏ (H-02), API gọi món (H-03 trở đi), màn hình bếp, báo cáo doanh thu.
- Bảng lịch sử thay đổi trạng thái món.
- Kiểm tra nghiệp vụ như giới hạn 50 dòng/99 phần (BR-17) và khung giờ bán (BR-08): thuộc tầng ứng dụng.

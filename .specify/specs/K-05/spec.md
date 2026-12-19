# Đặc tả: Thẻ KDS quá ngưỡng đổi màu

**Mã PBI**: K-05
**Hạng mục lộ trình**: K-05
**Ngày tạo**: 2026-12-19
**Trạng thái**: Sẵn sàng lập kế hoạch

Phạm vi FE (kèm một điểm đọc nhỏ ở BE để vai trò Bếp đọc được ngưỡng — xem Giả định). Phụ thuộc K-02 (đã ✅), B-07 (đã ✅). Tiêu chí xong: thẻ quá ngưỡng đổi màu.

## Mô tả tổng quan

Trên màn hình bếp (KDS), mỗi lượt gọi là một thẻ có số phút đã chờ. Khi thẻ chờ tới/vượt ngưỡng cảnh báo bếp của chi nhánh (mặc định 15 phút, Owner cấu hình 1–240 phút ở B-07), thẻ phải đổi sang màu cảnh báo để bếp nhận ra đơn đang trễ.

## Kịch bản & luồng người dùng

### Luồng chính

Given thẻ lượt gọi B01 đã chờ từ 10:00, ngưỡng cảnh báo bếp của chi nhánh là 15 phút.
When thời gian chờ đạt 15 phút, Then thẻ B01 chuyển sang màu cảnh báo (nổi bật hơn hẳn thẻ thường); thẻ có thời gian chờ dưới ngưỡng vẫn giữ màu thường.

### Kịch bản chấp nhận

1. **Given** ngưỡng 15 phút, thẻ chờ 14 phút, **When** màn bếp hiển thị, **Then** thẻ giữ màu thường.
2. **Given** ngưỡng 15 phút, thẻ chờ 15 phút, **When** màn bếp hiển thị, **Then** thẻ có màu cảnh báo.
3. **Given** Owner đổi ngưỡng chi nhánh thành 20 phút, **When** bếp mở/tải lại màn bếp, **Then** thẻ chờ 15 phút không còn cảnh báo, thẻ chờ 20 phút mới cảnh báo.
4. **Given** bếp đang mở màn hình, thẻ mới chưa đủ ngưỡng, **When** đồng hồ chạy tới mốc ngưỡng (vòng cập nhật định kỳ), **Then** thẻ tự đổi màu không cần thao tác.
5. **Given** người dùng là Bếp/Quản lý/Chủ, **When** xem màn bếp, **Then** cả ba vai trò đều thấy đúng ngưỡng của chi nhánh đang làm việc.
6. **Given** không đọc được ngưỡng (lỗi mạng, chưa cấu hình), **When** màn bếp hiển thị, **Then** dùng ngưỡng mặc định 15 phút, thẻ vẫn hiển thị bình thường.
7. **Given** người dùng là Owner/Quản lý chuyển sang chi nhánh khác, **When** màn bếp tải dữ liệu, **Then** ngưỡng cảnh báo đổi theo chi nhánh mới.

### Trường hợp biên

- Thẻ có nhiều món chờ khác giờ: thời gian chờ của thẻ tính từ món gọi sớm nhất (đã có từ K-02).
- Ngưỡng tối thiểu 1 phút: thẻ chờ từ 1 phút trở lên đã cảnh báo.
- Mất mạng khi tải ngưỡng nhưng vẫn có dữ liệu thẻ cũ: giữ thẻ hiển thị, dùng ngưỡng mặc định 15 (không chặn màn bếp).

## Yêu cầu chức năng

- **FR-001**: Hệ thống PHẢI hiển thị thẻ lượt gọi có thời gian chờ từ ngưỡng cảnh báo trở lên bằng màu cảnh báo nổi bật (khác rõ thẻ thường); thẻ dưới ngưỡng giữ màu thường.
- **FR-002**: Hệ thống PHẢI lấy ngưỡng cảnh báo bếp theo chi nhánh đang làm việc (giá trị Owner cấu hình ở B-07); khi không đọc được thì dùng mặc định 15 phút.
- **FR-003**: Vai trò Bếp, Quản lý và Chủ xem màn bếp đều PHẢI nhận được đúng ngưỡng cảnh báo của chi nhánh (không được từ chối vai trò Bếp khi đọc riêng ngưỡng này).
- **FR-004**: Màu cảnh báo PHẢI tự cập nhật khi thời gian chờ tăng qua ngưỡng (vòng cập nhật định kỳ của màn bếp) mà không cần tải lại trang.
- **FR-005**: Khi đổi chi nhánh làm việc, ngưỡng cảnh báo PHẢI đổi theo chi nhánh mới.

## Tiêu chí thành công

- **SC-001**: 100% thẻ có thời gian chờ từ ngưỡng trở lên được đánh dấu cảnh báo; 0% thẻ dưới ngưỡng bị đánh dấu.
- **SC-002**: Thẻ đổi màu trong vòng một vòng cập nhật định kỳ (≤ 30 giây) sau khi chờ qua ngưỡng.
- **SC-003**: Owner đổi ngưỡng xong, lần mở/tải màn bếp kế tiếp hiển thị đúng ngưỡng mới cho cả vai trò Bếp.

## Giả định

- "Quá ngưỡng" được hiểu là thời gian chờ (làm tròn xuống theo phút, như K-02 đang hiển thị) **đạt hoặc vượt** ngưỡng cảnh báo; ví dụ ngưỡng 15 thì thẻ hiện "15 phút" đã đổi màu.
- B-07 chỉ cho Owner/Manager xem cấu hình chi nhánh (FR-004 của B-07 cấm Bếp đọc cấu hình), nên bổ sung một cách đọc tối thiểu **chỉ trả ngưỡng cảnh báo bếp** cho nhóm vai trò dùng màn bếp (Bếp/Quản lý/Chủ), không nới quyền của B-07.
- Màu cảnh báo dùng tông đỏ trên nền tối của layout KDS, kèm giữ độ tương phản để đọc được thẻ.

## Ngoài phạm vi

- Đổi màu dòng trong chế độ gộp món (K-06) và danh sách món không phải thẻ.
- Âm thanh/nhắc lại khi quá ngưỡng.
- Chuyển trạng thái thẻ, nút hoàn tác (K-04) và realtime (RT-05).

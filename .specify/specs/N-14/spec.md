# Đặc tả tính năng: Định dạng tiền VNĐ, giờ, ngày dùng chung

**Mã PBI**: N-14
**Hạng mục lộ trình**: N-14
**Ngày tạo**: 2026-12-05
**Trạng thái**: Sẵn sàng lập kế hoạch

## Mô tả tổng quan

Mọi màn hình (menu khách, bếp, quản lý, doanh thu) đều hiển thị tiền, giờ và ngày. Hạng mục này gom cách hiển thị về một chỗ dùng chung để cùng một giá trị luôn hiện giống nhau ở mọi nơi, theo thói quen người Việt: tiền "45.000 đ", giờ "6:00", ngày "05/12/2026". Phạm vi: chỉ frontend, 1 giờ.

## Kịch bản & luồng người dùng

### Luồng chính

Lập trình viên làm màn hình bất kỳ gọi hàm định dạng dùng chung thay vì tự ghép chuỗi; người dùng cuối thấy tiền, giờ, ngày nhất quán.

### Kịch bản chấp nhận

1. **Given** số tiền 45000 **When** định dạng tiền **Then** hiện "45.000 đ".
2. **Given** số tiền 0 và 1250000 **When** định dạng tiền **Then** hiện "0 đ" và "1.250.000 đ".
3. **Given** giờ "06:00" (hoặc thời điểm lúc 6 giờ sáng) **When** định dạng giờ **Then** hiện "6:00"; "18:30" hiện "18:30".
4. **Given** một thời điểm **When** định dạng ngày **Then** hiện "dd/MM/yyyy" theo giờ Việt Nam; định dạng ngày giờ hiện "HH:mm dd/MM/yyyy".
5. **Given** khung giờ bán 06:00–10:00 **When** định dạng khung giờ **Then** hiện "6:00–10:00"; nhãn "Bán từ 6:00" cho giờ bắt đầu.

### Trường hợp biên

- Giá trị rỗng, không phải số hoặc không hợp lệ: hiện dấu "—", không hiện "NaN" hay "Invalid Date".
- Số âm vẫn hiện đúng dấu ("-5.000 đ").
- Thời điểm gần nửa đêm theo UTC phải hiện đúng ngày theo giờ Việt Nam.
- Tiền luôn là số nguyên VNĐ; số lẻ được làm tròn về số nguyên gần nhất.

## Yêu cầu chức năng

- **FR-001**: Hệ thống PHẢI định dạng tiền VNĐ với dấu chấm ngăn cách hàng nghìn và hậu tố " đ" (ví dụ 45000 → "45.000 đ").
- **FR-002**: Hệ thống PHẢI định dạng giờ không đệm số 0 ở giờ ("6:00", "18:30") từ chuỗi giờ "HH:mm[:ss]" hoặc từ thời điểm.
- **FR-003**: Hệ thống PHẢI định dạng ngày "dd/MM/yyyy" và ngày giờ "HH:mm dd/MM/yyyy" theo múi giờ Việt Nam.
- **FR-004**: Hệ thống PHẢI định dạng khung giờ "6:00–10:00" và nhãn "Bán từ 6:00".
- **FR-005**: Giá trị rỗng/không hợp lệ PHẢI hiện "—", không gây lỗi.
- **FR-006**: Các hàm PHẢI được dùng chung từ một nơi duy nhất, có kiểm thử tự động.

## Tiêu chí thành công

- **SC-001**: 100% ví dụ trong kịch bản chấp nhận cho kết quả đúng.
- **SC-002**: Không còn chuỗi "NaN"/"Invalid Date" với mọi đầu vào rỗng/sai.
- **SC-003**: Mọi kiểm tra build, test, lint của frontend đều qua.

## Giả định

- Múi giờ hiển thị cố định là Việt Nam (UTC+7), vì chuỗi chỉ hoạt động tại Việt Nam.
- Ký hiệu tiền là "đ" (theo tiêu chí lộ trình), không dùng "₫".
- Giờ dạng 24 giờ.

## Ngoài phạm vi

- Áp dụng vào từng màn hình cụ thể (làm ở các hạng mục màn hình sau).
- Đa ngôn ngữ, đa tiền tệ.
- Phân tích chuỗi người dùng nhập.

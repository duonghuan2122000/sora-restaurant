# Đặc tả: F-10

**Mã PBI**: F-10
**Hạng mục lộ trình**: F-10
**Ngày tạo**: 2026-12-09
**Trạng thái**: Nháp

## Mô tả

Hàm thuần ở FE: tính giá dòng giỏ = (giá biến thể + tổng giá topping) × số lượng, và sinh khóa gộp dòng (cùng món + cùng biến thể + cùng topping + cùng ghi chú → gộp). Nghiệp vụ: `docs/nghiep-vu.md` mục 3 (Chọn món & tùy chọn). Giá chỉ để hiển thị; server luôn tính lại khi gửi đơn.

## Kịch bản chấp nhận

1. Giá dòng = (biến thể + topping) × SL; không biến thể thì lấy giá món; tiền là số nguyên VNĐ.
2. Khóa gộp không phụ thuộc thứ tự topping; ghi chú được chuẩn hóa (trim) trước khi so sánh; khác bất kỳ thứ gì → khóa khác.

## Yêu cầu

- **FR-001**: `lineUnitPrice(base, toppingPrices)` và `lineTotal(base, toppingPrices, qty)`.
- **FR-002**: `lineKey({itemId, variantId, toppingIds, note})` ổn định, không va chạm giữa các tổ hợp khác nhau.

## Ngoài phạm vi

Store giỏ (F-11), UI chi tiết món, gọi API.

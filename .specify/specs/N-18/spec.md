# Đặc tả tính năng: Layout KDS toàn màn hình

**Mã PBI**: N-18
**Hạng mục lộ trình**: N-18
**Ngày tạo**: 2026-12-05
**Trạng thái**: Đã thi công

## Mô tả tổng quan

Màn hình bếp (KDS) đặt trên tablet/TV trong bếp, cần đọc được từ xa. Hạng mục này tạo khung layout cho bề mặt `/kds`: toàn màn hình, nền tối, chữ lớn, có đầu trang và vùng nội dung. Chưa có nghiệp vụ thẻ lượt gọi (thuộc K-02). Phạm vi FE, phụ thuộc N-15.

## Kịch bản chấp nhận

1. **Given** mở `/kds` **When** trang tải **Then** hiển thị trong layout KDS toàn chiều cao màn hình.
2. **Given** người dùng đang chọn giao diện sáng **When** mở `/kds` **Then** KDS vẫn nền tối.
3. **Given** layout KDS **When** xem **Then** chữ cơ bản lớn hơn các bề mặt khác.

## Yêu cầu chức năng

- **FR-001**: Mọi route dưới `/kds` PHẢI dùng chung một layout KDS.
- **FR-002**: Layout PHẢI chiếm toàn chiều cao màn hình, nền tối cố định (không phụ thuộc chế độ sáng/tối).
- **FR-003**: Layout PHẢI dùng chữ cơ bản lớn và có đầu trang cùng vùng nội dung để màn K-02 gắn vào.

## Tiêu chí thành công

- **SC-001**: Test tự động xác nhận layout ép nền tối và `/kds` dùng layout.
- **SC-002**: Build, test, lint đều qua.

## Ngoài phạm vi

Thẻ lượt gọi, âm thanh, realtime (K-02 trở đi).

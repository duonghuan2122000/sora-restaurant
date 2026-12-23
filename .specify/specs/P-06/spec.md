# Đặc tả tính năng: Menu khách chỉ lấy món riêng Đã duyệt

**Mã PBI**: P-06
**Hạng mục lộ trình**: P-06
**Ngày tạo**: 2026-12-22

## Mô tả tổng quan
Khách chỉ thấy và gọi được món riêng chi nhánh đã được Owner duyệt (nghiệp vụ mục 4.7).

## Kịch bản chấp nhận
1. Món Nháp / Chờ duyệt / Từ chối: không có trong menu (QR bàn và mã chi nhánh), gửi đơn kèm id món bị từ chối.
2. Owner duyệt: món hiện ngay (không chờ cache hết hạn) và gọi được.
3. Chi nhánh khác: không thấy, không gọi được.

## Yêu cầu chức năng
- **FR-001**: Mọi đường khách dùng món (menu, giỏ, gửi đơn) PHẢI chỉ nhận món riêng Đã duyệt của đúng chi nhánh.
- **FR-002**: Sau khi duyệt, menu khách PHẢI cập nhật ngay.

## Tiêu chí thành công
- **SC-001**: 0 món chưa duyệt lọt tới khách; món vừa duyệt thấy được ngay ở lần tải kế tiếp.

## Ngoài phạm vi
- Sửa món đã duyệt giữ bản cũ (P-07); thông báo (P-08).

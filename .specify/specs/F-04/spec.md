# Đặc tả: F-04

**Mã PBI**: F-04
**Hạng mục lộ trình**: F-04
**Ngày tạo**: 2026-12-07
**Trạng thái**: Nháp

## Mô tả tổng quan

Chuẩn bị kiểu dữ liệu (type) và dữ liệu giả cho menu khách ở FE, bám theo hợp đồng JSON của `GET /api/customer/sessions/{token}/menu` (E-11), để các hạng mục FE sau (F-05…F-12) dựng UI menu khách mà không cần chờ nối API thật.

## Kịch bản & luồng người dùng

### Luồng chính

Lập trình viên FE import type `CustomerMenu`/`MenuCategory`/`MenuItem` và hàm lấy dữ liệu giả từ một module dùng chung; dùng ngay trong component mà không phải tự đoán lại hình dạng dữ liệu hay tự chế dữ liệu mẫu riêng từng màn hình.

### Kịch bản chấp nhận

1. Import type từ module menu khách → gán đúng cho dữ liệu trả về của hàm dữ liệu giả mà không cần ép kiểu (type-check qua).
2. Gọi hàm lấy dữ liệu giả → nhận về ít nhất 2 danh mục, mỗi danh mục có ít nhất 1 món, có đủ các trường theo hợp đồng E-11 (`id, name, items[].{id, category_id, name, price, compare_price, station, sold_out}`).
3. Dữ liệu giả có ít nhất 1 món ở trạng thái `sold_out: true` để các màn hình sau dựng được giao diện "Tạm hết" ngay từ đầu.

### Trường hợp biên

- `compare_price` có thể là `null` (món không khuyến mãi) — type phải cho phép.
- Danh mục có thể không có món nào (mảng `items` rỗng) vẫn hợp lệ theo type.

## Yêu cầu chức năng

- **FR-001**: Hệ thống PHẢI định nghĩa type mô tả đúng hình dạng JSON của menu khách theo hợp đồng E-11 (danh mục chứa danh sách món, các trường món gồm `id, category_id, name, price, compare_price, station, sold_out`).
- **FR-002**: Hệ thống PHẢI cung cấp một hàm trả về dữ liệu giả hợp lệ theo type ở FR-001, dùng chung được cho nhiều màn hình khách (F-05…F-12) trong lúc chưa nối API thật.
- **FR-003**: Dữ liệu giả PHẢI đủ đa dạng để dựng được các trạng thái hiển thị đã biết trước: món đang bán, món tạm hết, món có giá gốc (khuyến mãi) và món không có giá gốc.

## Tiêu chí thành công

- **SC-001**: Mọi màn hình menu khách làm sau (F-05…F-12) dùng lại được type và dữ liệu giả này mà không cần sửa hình dạng dữ liệu.
- **SC-002**: Khi nối API thật về sau, chỉ cần thay nguồn dữ liệu (đổi hàm gọi), không cần đổi type hay đổi code hiển thị đã viết dựa trên type này.

## Thực thể chính

- **MenuCategory**: `id`, `name`, `items: MenuItem[]`.
- **MenuItem**: `id`, `category_id`, `name`, `price` (số nguyên VNĐ), `compare_price` (số nguyên VNĐ hoặc `null`), `station`, `sold_out` (boolean).

## Giả định

- Hợp đồng JSON của E-11 đã chốt (dòng `✅ E-11` trong `docs/lo-trinh.md`) và không đổi trong phạm vi hạng mục này; F-04 chỉ phản chiếu lại hợp đồng đó ở FE, không mở rộng thêm trường ngoài hợp đồng (ảnh, mô tả, nhãn, khung giờ... nằm ở hạng mục khác theo đúng phần "Ngoài phạm vi" của E-11).
- Dữ liệu giả đặt cố định trong code (không gọi API), vì mục tiêu hạng mục là có type + dữ liệu để dựng UI, chưa phải nối luồng thật.

## Ngoài phạm vi

- Gọi API thật `GET /api/customer/sessions/{token}/menu` (thuộc hạng mục nối luồng khách sau này).
- Hiển thị UI menu (đầu trang, thanh danh mục, thẻ món...) — thuộc F-05…F-12.
- Các trường ngoài hợp đồng E-11 (ảnh, mô tả, nhãn, khung giờ bán, tùy chọn/biến thể).

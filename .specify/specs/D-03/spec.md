# Đặc tả tính năng: Bàn của chi nhánh và token QR

**Mã PBI**: D-03
**Hạng mục lộ trình**: D-03
**Ngày tạo**: 2026-12-05
**Trạng thái**: Đã thi công (BE)

## Mô tả tổng quan

Manager (và Owner) tạo, xem, sửa, xóa bàn của chi nhánh; mỗi bàn thuộc một khu vực (D-01), có tên, số ghế, trạng thái bật/tắt và một token QR ngẫu nhiên, duy nhất, do hệ thống sinh khi tạo bàn. Phạm vi: BE (migration `tables` + API), 3 giờ, phụ thuộc D-01.

## Kịch bản chấp nhận

1. Tạo bàn "B01" khu vực Tầng 1 → 201, có `qr_token` ≥ 12 ký tự, khác token của mọi bàn khác; client gửi `qr_token` cũng bị bỏ qua.
2. Tên trùng (không phân biệt hoa/thường) trong cùng chi nhánh → 422; chi nhánh khác dùng lại được.
3. Tên rỗng/chỉ khoảng trắng/quá 30 ký tự, thiếu khu vực, khu vực của chi nhánh khác, số ghế ngoài 1–100 → 422.
4. Sửa tên, khu vực, số ghế, bật/tắt; token không đổi khi sửa (đổi QR thuộc D-06).
5. Bàn của chi nhánh A gọi qua chi nhánh B → 404.
6. Khu vực còn bàn không xóa được (409 `area_not_empty`, quy tắc từ D-01 nay đếm bàn thật); xóa bàn xong thì xóa được khu vực.
7. Chỉ Owner/Manager (Manager chỉ chi nhánh được giao); Staff/Kitchen 403, chưa đăng nhập 401.
8. Tạo/sửa/xóa bàn ghi nhật ký (`table.create|update|delete`) kèm chi nhánh.

## Yêu cầu chức năng

- **FR-001**: Lưu bàn gắn một chi nhánh và một khu vực cùng chi nhánh; gồm tên, số ghế (mặc định 4), bật/tắt (mặc định bật), `qr_token`.
- **FR-002**: `qr_token` ngẫu nhiên 24 ký tự chữ-số, unique toàn hệ thống (unique index), không nhận từ client.
- **FR-003**: Tên 1–30 ký tự sau trim, không trùng trong chi nhánh (unique `branch_id + name_key`).
- **FR-004**: CRUD: danh sách, xem, tạo, sửa (cập nhật từng phần), xóa.
- **FR-005**: Quyền và nhật ký như khu vực (D-01).

## Giả định (tự chọn)

- Khu vực là bắt buộc khi tạo bàn (`tables.area_id` NOT NULL).
- Xóa bàn là xóa cứng; khi có phiên bàn (F-01) sẽ cân nhắc lại.
- Token trả về trong mọi phản hồi bàn để màn QR dùng; đổi/thu hồi token ở D-06.

## Ngoài phạm vi

Tạo hàng loạt (D-04), màn FE (D-05), đổi QR (D-06), sinh ảnh QR/PDF, lọc theo khu vực.

# Đặc tả tính năng: Kênh `session.{token}` — đóng bàn, chuyển bàn

**Mã PBI**: RT-07
**Hạng mục lộ trình**: RT-07
**Phạm vi**: BE+FE · 2 giờ · phụ thuộc RT-06, S-09, S-17

## Yêu cầu
- FR-001: Đóng bàn (nhân viên đóng, hoặc tự đóng theo BR-11) phát sự kiện lên `session.{token}` sau khi commit.
- FR-002: Chuyển bàn phát sự kiện kèm bàn cũ, bàn mới, tên bàn mới; không chứa token.
- FR-003: Mọi trang khách đang mở (menu, giỏ, xác nhận, đơn) hiện "Cảm ơn quý khách" khi bàn đóng (BR-06); tải lại vẫn giữ; quét QR mới vào bình thường.
- FR-004: Khi chuyển bàn, trang khách đổi theo bàn mới và báo khách. Khách ngồi ở bàn đã gộp vào phiên không bị chuyển.
- FR-005: Tải lại trang hoặc nối lại mạng thì đồng bộ lại trạng thái (BR-12).
- FR-006: Thao tác bị từ chối không phát sự kiện.

## Ngoài phạm vi
- Gộp bàn, mở lại phiên (không phát sự kiện), kênh menu (RT-08).

## Quyết định tự chọn (không có người dùng)
- Nghe kênh ở `CustomerLayout` thay vì từng trang; trang "Đơn của bàn" chỉ `stopListening`, không rời kênh.
- Tự đóng bàn bỏ trống (BR-11) cũng phát sự kiện đóng.
- Sự kiện chuyển bàn có `from_table_id` để chỉ khách ở đúng bàn cũ đổi theo.
- `GET /customer/sessions/{token}/orders` thêm `session.table_id|table_name|merged_table_ids` để bù sự kiện lỡ (chỉ thêm field).
- Gộp bàn không phát sự kiện: khách ở phiên nguồn thấy "Cảm ơn" khi tải lại (giống hành vi trang đơn hiện có).

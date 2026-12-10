# Đặc tả: Màn xác nhận gửi đơn

**Mã PBI**: H-04
**Hạng mục lộ trình**: H-04
**Phạm vi**: FE, 2 giờ. Phụ thuộc F-12, H-03 (hđ). Liên quan BR-03.

- Giỏ `/m/cart` → nút "Gửi đơn" sang `/m/confirm` (tóm tắt dòng + tổng).
- "Xác nhận gửi đơn" gọi `POST /api/customer/sessions/{token}/orders`; khóa nút khi đang gửi (chống bấm 2 lần).
- Thành công: xóa giỏ, về `/m`. Lỗi: hiện thông báo, giữ giỏ; thử lại dùng cùng `idempotency_key` nếu giỏ không đổi.
- Ngoài phạm vi: xử lý lỗi theo dòng hết món/đổi giá (H-05), hỏi lại khi vượt BR-17.

# Đặc tả: Endpoint gửi lượt gọi

**Mã PBI**: H-03
**Hạng mục lộ trình**: H-03
**Phạm vi**: BE, 3 giờ. Phụ thuộc H-02, F-02. Liên quan BR-03, BR-17.

## Yêu cầu
- `POST /api/customer/sessions/{token}/orders` body `{idempotency_key, note?, lines:[{item_id, qty, option_ids?, seen_price?, note?}]}`.
- Chi nhánh lấy từ phiên (không nhận từ client). Giá tính lại bằng `price_cart` (H-02); đơn lưu snapshot tên/giá/tùy chọn.
- Idempotency (BR-03): cùng `idempotency_key` trong cùng phiên trả lại lượt đã tạo (200, `replayed: true`), không tạo thêm.
- BR-17: tối đa 50 dòng, mỗi dòng 1..99 phần; vượt → 422.
- Lỗi theo dòng (hết món, đổi giá, ngoài khung giờ, tùy chọn sai) → 422 `validation_failed` kèm `errors["line_N"]`, không tạo gì.
- `branches.auto_confirm = true` → lượt `confirmed` ngay; ngược lại `pending`.
- Phiên đóng → 409 `session_closed`; chi nhánh tắt gọi món → 409 `ordering_disabled`.
- Rate limit 10 lượt / 5 phút / phiên.
- Ngoài phạm vi: realtime/thông báo bếp, nhân viên xác nhận, UI.

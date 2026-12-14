# H-09 — Trang "Cảm ơn quý khách" khi phiên đã đóng (chế độ gọn, FE)
- Sửa `app/fe/src/views/customer/OrdersView.vue`: nếu `GET /customer/sessions/{token}/orders` trả 200 với `session.status = closed`, hoặc lỗi 409 `session_closed`, hiện khối `data-test="thanks"` (Cảm ơn quý khách, quét lại QR để gọi thêm) thay cho danh sách đơn.
- BE không đổi: `orders::list` trả 200 kèm status closed; token lạ 404 `invalid_session_token` vẫn là lỗi chung.
- Test: `app/fe/src/__tests__/orders-view.spec.ts` (2 ca mới, BR-06).
- Wiki nên cập nhật: trang prototype/khách hàng và lộ trình (H-09 ✅).

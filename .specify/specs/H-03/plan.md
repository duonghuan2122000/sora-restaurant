# Kế hoạch H-03
- Sửa `app/be/src/http/handlers/orders.rs` (thêm `create`), `app/be/src/routes/api/orders.rs` (route POST); thêm `app/be/tests/order_submit.rs`.
- Dùng `price_cart` (H-02); idempotency theo `order_batches.idempotency_key` unique: kiểm tra trước, race thì insert lỗi → tra lại khóa. Khóa thuộc phiên khác → 409.
- Quyết định tự chọn: BR-17 vượt giới hạn trả 422 (FE hỏi lại khách), không có cờ bỏ qua.
- Khi auto_confirm: batch `confirmed` + `confirmed_at`; item vẫn `pending` (trạng thái bếp) nhưng có `confirmed_at`.
- Rủi ro: rate limit dùng store của framework.

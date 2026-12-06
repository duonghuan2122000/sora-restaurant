# Kế hoạch H-06
- Sửa: `app/be/src/routes/api/orders.rs` (route GET); thêm `app/be/src/http/handlers/orders.rs`, khai báo trong `handlers/mod.rs`.
- Thêm test `app/be/tests/session_orders.rs`.
- Quyết định: đường dẫn `/customer/sessions/{token}/orders` (cùng họ G-01); hai truy vấn (lượt; món JOIN theo `session_id`) rồi ghép trong bộ nhớ; không phân trang; phiên `closed` vẫn đọc được.
- Rủi ro: lộ đơn phiên khác — mọi truy vấn lọc theo `session_id` lấy từ token.

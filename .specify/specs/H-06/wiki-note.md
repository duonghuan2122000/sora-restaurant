# Wiki note H-06 — API đơn của bàn
- Đã làm: `GET /api/customer/sessions/{token}/orders` (chỉ đọc) trả `session.status`, `batches[]` (kèm `items[]` snapshot + mốc thời gian) và `total` (không tính món `cancelled`).
- File chính: `app/be/src/http/handlers/orders.rs`, `app/be/src/routes/api/orders.rs`, test `app/be/tests/session_orders.rs`.
- Quyết định: định danh phiên chỉ qua token phiên (cùng họ G-01); token sai trả 404 `invalid_session_token`; phiên `closed` vẫn đọc được; không phân trang; chưa có realtime (RT).
- Trang wiki nên cập nhật: wiki cong-nghe (API khách), lo-trinh (H-06 xong), nghiep-vu mục theo dõi đơn.
- Môi trường: `cargo test` cần MySQL (đã cài mysql-server cục bộ để chạy).

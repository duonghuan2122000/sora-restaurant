# Khởi động nhanh: F-02 — Quét QR mở/tham gia phiên bàn

1. Tạo chi nhánh `active` và bàn `active = true` có `qr_token` (qua seeder N-11 hoặc API D-03), lấy giá trị `qr_token`.
2. `curl -X POST http://127.0.0.1:8000/api/customer/scan/<qr_token>` → `201`, ghi lại `session.token` trong phản hồi.
3. Gọi lại đúng lệnh ở bước 2 → `200`, `session.token` giống bước 2, `joined: true`.
4. `UPDATE branches SET status = 'paused' WHERE id = ...` → gọi lại bước 2 → `409 branch_unavailable`.
5. Đổi chi nhánh lại `active`, `UPDATE tables SET active = false WHERE id = ...` → gọi lại → `409 table_inactive`.
6. Gọi với token ngẫu nhiên không tồn tại → `404 invalid_qr_token`.

# Wiki note: F-02 — Quét QR mở/tham gia phiên bàn

- **Đã làm**: `POST /api/customer/scan/{token}` (công khai, không đăng nhập). Xác định bàn/chi nhánh chỉ qua `tables.qr_token` (BR-15, không nhận branch_code từ client). Kiểm tra theo thứ tự: token hợp lệ → bàn `active` → chi nhánh `status == 'active'`. Nếu bàn chưa có phiên `open` → tạo phiên mới (`201`); nếu đã có → trả về đúng phiên đó (`200`, `joined: true`). Chống tạo trùng phiên khi nhiều yêu cầu đồng thời bằng `SELECT ... FOR UPDATE` trong `db::transaction`.
- **File code chính**: `app/be/src/http/handlers/customer_sessions.rs` (handler), `app/be/src/services/table_sessions.rs` (sinh mã phiên), `app/be/src/routes/api/customer.rs` (route), test `app/be/tests/customer_scan.rs` (7 test).
- **Mã lỗi mới (quy ước N-12)**: `invalid_qr_token` (404), `table_inactive` (409), `branch_unavailable` (409, gộp chung `paused`/`closed`).
- **Quyết định/quy tắc mới**:
  - Chi nhánh `paused` và `closed` dùng chung 1 mã lỗi `branch_unavailable` ở góc nhìn khách (xem spec.md mục Giả định).
  - Không trả `opened_at` dạng datetime trong response (tránh phụ thuộc kiểu dữ liệu ngày giờ chưa dùng trong dự án); chỉ trả `token`/`status`.
  - Không giới hạn tốc độ (rate limit) ở F-02 — để lại cho các hạng mục có yêu cầu rõ (G-01, H-03).
- **Trang wiki nên cập nhật**: trang nghiệp vụ "Luồng khách" (bổ sung chi tiết API quét QR — mã lỗi, hợp đồng JSON); trang kiến trúc BE phần "làn F" (thêm module `table_sessions`, `customer_sessions`); có thể thêm liên kết chéo tới trang BR-15/BR-06.
- **Tài liệu đặc tả đầy đủ**: `.specify/specs/F-02/{spec,plan,tasks}.md`, `contracts/scan.md`, `quickstart.md`, `evidence/`.

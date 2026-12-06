# Wiki note — G-01: Migration + API khách gọi nhân viên

**Đã làm**: Thêm bảng `service_requests` (session_id, type, note, status, handled_by, handled_at) và
API `POST /customer/sessions/{token}/service-requests` cho khách gửi yêu cầu `call_staff` / `need_item`
/ `other` tới nhân viên. Chặn: trùng loại đang mở (`pending`/`acknowledged`) trên cùng bàn (qua phiên
`open` hiện tại), chống spam 30 giây/loại, rate limit chung 10 lượt/5 phút theo phiên (tính cả lượt bị
chặn). Chưa gồm xử lý yêu cầu của nhân viên (G-03) hay UI khách (G-02).

**File code chính**:
- `app/be/database/migrations/2026_12_06_000030_create_service_requests_table.rs`
- `app/be/src/http/handlers/service_requests.rs`
- `app/be/src/routes/api/calls.rs` (route lane G)
- `app/be/tests/service_requests.rs` (9 test case)

**Quyết định/quy tắc mới**:
- Chặn trùng/chống spam tính theo `session_id` của phiên `open` hiện tại của bàn, không thêm cột
  `table_id` denormalize (một bàn chỉ có tối đa 1 phiên `open` theo F-01, nên tương đương "theo bàn").
- Dùng `rate_limit::attempt` (không phải `check`+`hit`) để tính MỌI lượt gửi (kể cả bị chặn trùng/cooldown)
  vào hạn mức chung — khớp tinh thần "rate limit" chống spam diện rộng của lộ trình.
- Phải bind `laravel::now()` cho `created_at` khi insert (không dùng SQL `NOW()`), vì so sánh cooldown
  30s ở server dùng đồng hồ ứng dụng (để test dùng `app.travel` chạy đúng).
- Mã lỗi riêng: `invalid_session_token` (404), `session_closed` (409), `duplicate_request` (409),
  `request_cooldown` (429), `too_many_requests` (429, rate limit chung).

**Trang wiki nên cập nhật**: trang nghiệp vụ về "khách gọi nhân viên"/service requests (nếu có, theo
BR-03/BR-17 và mục 8 mô hình dữ liệu trong `docs/nghiep-vu.md`), trang kiến trúc BE về rate limiting
(`laravel::rate_limit`) nếu wiki có mục riêng, và trang lộ trình đánh dấu G-01 xong (G-02/G-03 phụ thuộc).

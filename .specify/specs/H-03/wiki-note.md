# H-03 — ghi chú wiki
- Đã làm: `POST /api/customer/sessions/{token}/orders` (handler `orders::create`) gửi lượt gọi, dùng `price_cart` (H-02).
- Code chính: app/be/src/http/handlers/orders.rs, routes/api/orders.rs, tests/order_submit.rs.
- Quy tắc: idempotency theo `idempotency_key` (cùng phiên → 200 `replayed: true`; phiên khác → 409); 1..50 dòng, qty 1..99 (BR-17, vượt → 422); `auto_confirm` → batch `confirmed` + `confirmed_at`; lỗi dòng → 422 `validation_failed` với `errors.line_N` (`sold_out`, `price_changed:cũ:mới`, `outside_window:từ:đến`, `invalid_option`, `invalid_qty`, `unavailable`); 409 `session_closed` / `ordering_disabled`; rate limit 10/5 phút/phiên.
- Quyết định: BR-17 từ chối cứng ở server, FE tự hỏi lại khách trước khi gửi.
- Chưa làm: realtime/thông báo bếp, nhân viên xác nhận, test rate limit.
- Trang wiki nên cập nhật: nghiệp vụ gọi món, cong-nghe API khách, lộ trình H-03.

# Nghiên cứu: Spike xác thực cho frontend tách riêng (N-01)

Nguồn: tài liệu trong crate `laravel-rust-0.1.6/docs` (`authentication.md`, `session.md`, `csrf.md`, `middleware.md`, `broadcasting.md`) và mã nguồn `laravel-rust-http-0.1.6/src/broadcast/channels.rs`.

## Sự thật đã xác minh từ framework

1. Nhóm middleware `api` (`src/routes/api.rs`) **không có session và không có CSRF**; `login/attempt/logout` trả lỗi server trên route `api`. Phương án token dùng `RequestGuard` + `Authenticate::via::<G>()`.
2. Nhóm `web` (`src/routes/web.rs`) có `StartSession`, mã hóa cookie, `PreventRequestForgery` (đặt cookie `XSRF-TOKEN`, client gửi lại header `X-XSRF-TOKEN`).
3. `Routing::channels` đăng ký `POST /broadcasting/auth` **trong nhóm `web`** (session + CSRF). Dùng token cho kênh phải tự đăng ký lại `Channels` như một handler `POST` thường.
4. CORS đã có sẵn `credentials: true` và `origins` = `FRONTEND_URL` (`src/config/cors.rs`), áp cho `api/*` và `broadcasting/auth`; cần thêm các path web dùng cho đăng nhập.
5. Session guard cần model `Authenticatable` (bảng `users`) → spike cần MySQL/MariaDB và một migration tối thiểu.

## Quyết định

- **Quyết định**: thử nghiệm **cookie session (nhóm `web`) cùng site**, dự kiến chọn làm phương án chính; token là phương án dự phòng chỉ được ghi vào docs nếu thử nghiệm cookie thất bại.
- **Lý do**: (a) `POST /broadcasting/auth` mặc định chạy trên session — cùng một cơ chế cho cả API và kênh riêng (N-05); (b) không lưu token ở JS (tránh XSS đánh cắp); (c) frontend và API ở cùng site (tên miền gốc) trong sản xuất nên cookie `SameSite=Lax` hoạt động; (d) đăng xuất/thu hồi tức thời, đổi mật khẩu tự đăng xuất thiết bị khác; (e) ít code tùy biến hơn.
- **Phương án khác**: Bearer token qua `RequestGuard` — đơn giản cho API stateless, không cần CSRF, nhưng phải tự lưu/xoay/thu hồi token, lưu ở trình duyệt dễ lộ qua XSS, và phải tự nối `Channels` cho `/broadcasting/auth`. Phù hợp nếu sau này có app di động riêng.

## Điểm cần kiểm chứng bằng thử nghiệm (không phải NEEDS CLARIFICATION)

- Cách để route JSON dưới `/api/...` dùng session: đặt route xác thực/`me` trong `web.rs` (không tiền tố `/api`), hoặc thêm middleware session vào nhóm `api`. Spike thử cách đầu (ít thay đổi nhất) và ghi hạn chế.
- `PreventRequestForgery` có chấp nhận request cross-origin cùng site (`localhost:5173` → `localhost:8000`) hay cần `allow_same_site`.
- Cờ cookie (`SameSite`, `Secure`, `HttpOnly`, domain) theo cấu hình `session`.

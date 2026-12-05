# Research: A-02 — Giới hạn số lần đăng nhập sai

## 1. Cơ chế đếm

- **Quyết định**: dùng `laravel::rate_limit` (`check` / `hit` / `clear`) của framework, theo đúng mẫu "Throttling login attempts" trong `docs/authentication.md` của crate.
- **Lý do**: có sẵn, lưu trong cache store mặc định (`CACHE_STORE=memory`, cần store hỗ trợ compare-and-swap — memory/database/redis đều được), trả lỗi `TooManyAttempts` → 429 kèm `Retry-After`.
- **Phương án khác**: bảng `login_attempts` trong MySQL (cần migration, nhiều code hơn); middleware `Throttle` theo route (đếm cả lần đăng nhập đúng, không xóa khi thành công) → loại.

## 2. Ngữ nghĩa giới hạn

- **Quyết định**: `Limit::per(5, 15.minutes())` cho khóa `login:<login>|<ip>`, `Limit::per(20, 15.minutes())` cho khóa `login-ip:<ip>`.
- **Lý do**: limit của framework là token bucket: cho dùng hết một lượt (burst) rồi trả lại đều (5/15 phút → 1 lượt mỗi 3 phút). Đạt mục tiêu chống dò và người thật bị khóa không quá lâu. Spec đã ghi theo ngữ nghĩa này.
- **Phương án khác**: cửa sổ cố định tự viết bằng cache counter → phải tự tính TTL, không cần thiết.

## 3. Khóa đếm và chuẩn hóa

- **Quyết định**: dùng cùng chuỗi `login` đã chuẩn hóa ở A-01 (`trim`, bỏ khoảng trắng, chữ thường); IP lấy từ `ValidRequest::request().ip()`. Lỗi validate (thiếu trường) xảy ra trước handler nên không bị đếm.
- **Thứ tự**: `check` cặp → `check` IP → `validate`; thất bại → `hit` cả hai; thành công → `clear` cặp.

## 4. Phản hồi 429 theo quy ước lỗi

- **Quyết định**: trong `src/http/error.rs`, khi lỗi là `TooManyAttempts` → message "Bạn đã thử quá nhiều lần, vui lòng thử lại sau N giây." (`code=too_many_requests`) và giữ header `Retry-After` / `X-RateLimit-*` của phản hồi gốc trên phản hồi chuẩn hóa (giải quyết "Giới hạn đã biết" trong `docs/yeu-cau-phi-chuc-nang.md`).
- **Lý do**: dùng chung được cho các rate limit sau (gửi đơn, gọi nhân viên).

## 5. Kiểm thử

- **Quyết định**: feature test HTTP trong `tests/auth_throttle.rs`; đổi IP bằng `.with_ip(..)`; hết thời gian khóa bằng `app.travel(..)` (cache theo đồng hồ ứng dụng).

# Nghiên cứu N-05

## Quyết định 1: ủy quyền bằng `Authenticated<User>` trong callback kênh
- **Lý do**: tài liệu framework — khách bị 403 tự động, không gọi callback; dùng chung cơ chế session đã chốt ở N-01.
- **Khác**: `Auth<User>` (tự kiểm tra tùy chọn) — không cần ở spike.

## Quyết định 2: client Echo dùng `authorizer` tùy biến gọi `fetch` với `credentials: 'include'` và `X-XSRF-TOKEN` đọc lúc gọi
- **Lý do**: Echo mặc định dùng XHR không gửi cookie chéo cổng (localhost:5173 → 8000) và không có header CSRF; `authorizer` cho kiểm soát đầy đủ, token luôn mới.
- **Khác**: `auth.headers` tĩnh (token cũ khi xoay) và `withCredentials` (tùy transport của pusher-js).

## Quyết định 3: hai kênh thử
`spike.private` (cần đăng nhập) và `spike.denied` (luôn false) để chứng minh quy tắc theo từng kênh.

## Quyết định 4: test BE bằng `app.post("/broadcasting/auth")` với `with_cookies_from`; sự kiện kiểm bằng `broadcast::fake()`.
Kiểm thử thực với Reverb chạy thật được thử tay nếu môi trường có MySQL/Reverb; nếu không thì ghi rõ giới hạn.

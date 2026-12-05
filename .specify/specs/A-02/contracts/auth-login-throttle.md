# Hợp đồng: POST /auth/login — giới hạn đăng nhập sai

Không đổi request/response thành công của A-01. Bổ sung:

| Tình huống | HTTP | Body |
|---|---|---|
| Sai mật khẩu / không tồn tại / tài khoản tắt (chưa hết lượt) | 422 | `{ "code": "invalid_credentials", "message": "Thông tin đăng nhập không đúng." }` |
| Hết lượt (cặp login+IP: 5, hoặc IP: 20) | 429 | `{ "code": "too_many_requests", "message": "Bạn đã thử quá nhiều lần, vui lòng thử lại sau N giây." }` |

Header của phản hồi 429: `Retry-After: <giây>` (kèm `X-RateLimit-Limit`, `X-RateLimit-Remaining` nếu framework gắn).

Lượt trả lại dần: cặp 1 lượt / 3 phút, IP 1 lượt / 45 giây. Đăng nhập thành công xóa bộ đếm của cặp.

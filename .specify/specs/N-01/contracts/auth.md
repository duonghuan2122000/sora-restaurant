# Hợp đồng spike: xác thực cookie session

Mọi request từ frontend gửi kèm cookie (`credentials: 'include'`) và header `X-XSRF-TOKEN` (giá trị cookie `XSRF-TOKEN`).

| Method | Path | Mô tả | Thành công | Lỗi |
| --- | --- | --- | --- | --- |
| GET | `/auth/csrf` | Lấy cookie `XSRF-TOKEN` + session | 204 | |
| POST | `/auth/login` `{email, password}` | Đăng nhập | 200 `{id,name,email}` | 422 sai thông tin; 419 thiếu/sai CSRF |
| GET | `/auth/me` | Người đang đăng nhập | 200 `{id,name,email}` | 401 chưa đăng nhập |
| POST | `/auth/logout` | Đăng xuất | 204 | 401 |

Path chính xác có thể điều chỉnh khi implement (ghi lại trong research/docs). CORS: chỉ `FRONTEND_URL`, `credentials: true`.

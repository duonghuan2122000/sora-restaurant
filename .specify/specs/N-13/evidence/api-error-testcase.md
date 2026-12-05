# Test case N-13: đọc lỗi API + lỗi theo trường

Log chạy: `unit-tests-result.log` (8 file, 47 test, tất cả PASS). `npm run build` và `npm run lint` qua.

| # | Input | Expected | Actual | Kết quả |
|---|---|---|---|---|
| 1 | 422 `validation_failed` + errors (có khóa lồng `items.0.quantity`) | ApiError status 422, code, message, errors đúng | đúng | PASS |
| 2 | 409 `table_closed` không có errors | code nghiệp vụ, errors `{}` | đúng | PASS |
| 3 | 401/403/404/429/500 đúng quy ước | status + code giữ nguyên | đúng | PASS |
| 4 | 502 body HTML | code `unknown_error`, thông báo tiếng Việt chung | đúng | PASS |
| 5 | 401 body `{}` (auth cũ) | status 401, "Bạn chưa đăng nhập." | đúng | PASS |
| 6 | errors sai dạng | chỉ giữ mảng chuỗi hợp lệ | `{b:['ok']}` | PASS |
| 7 | fetch ném lỗi mạng | status 0, `network_error`, tiếng Việt | đúng | PASS |
| 8 | useFormErrors: set/clearField/clear/ApiError khác/orphans | đúng như spec | đúng | PASS |
| 9 | FieldError render nhiều thông báo / rỗng | hiện / không render | đúng | PASS |

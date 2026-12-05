# Hợp đồng phản hồi lỗi API

```json
{
  "code": "validation_failed",
  "message": "Dữ liệu không hợp lệ.",
  "errors": { "email": ["Email không đúng định dạng."] }
}
```

- `code`: chuỗi chữ thường gạch dưới, ổn định.
- `message`: tiếng Việt, hiển thị được cho người dùng.
- `errors`: chỉ có khi `validation_failed`; khóa là tên trường như dữ liệu gửi lên (lồng nhau dùng dấu chấm), giá trị là mảng thông báo.

| code | HTTP | message mặc định |
|---|---|---|
| validation_failed | 422 | Dữ liệu không hợp lệ. |
| unauthenticated | 401 | Bạn chưa đăng nhập. |
| forbidden | 403 | Bạn không có quyền thực hiện thao tác này. |
| not_found | 404 | Không tìm thấy. |
| method_not_allowed | 405 | Phương thức không được hỗ trợ. |
| conflict | 409 | Thao tác xung đột với trạng thái hiện tại. |
| too_many_requests | 429 | Bạn thao tác quá nhanh, vui lòng thử lại sau. |
| server_error | 5xx | Hệ thống đang gặp sự cố, vui lòng thử lại sau. |

Lỗi nghiệp vụ: `ApiError::abort(status, "mã_riêng", "Thông báo tiếng Việt")`.

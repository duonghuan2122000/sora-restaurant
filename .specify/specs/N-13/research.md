# Nghiên cứu N-13

## Cách giữ tương thích `ApiError`

- **Quyết định**: giữ constructor `(status, message)` hiện có, thêm tham số tùy chọn thứ 3 `{ code, errors }`.
- **Lý do**: `auth.ts` và test cũ dùng `instanceof ApiError` và `status`.
- **Phương án khác**: đổi sang object-args (phá chữ ký, không cần).

## Thông báo khi sai quy ước

- **Quyết định**: bảng thông báo tiếng Việt cố định theo trạng thái (401, 403, 404, 422, 429, 5xx, mặc định), mã `unknown_error`; mất mạng → `network_error`, status 0.
- **Lý do**: `statusText` là tiếng Anh/trống (SC-002).
- **Phương án khác**: hiện `statusText` (vi phạm tiếng Việt).

## Thư viện form

- **Quyết định**: không thêm (vee-validate...) — chỉ composable nhẹ.
- **Lý do**: phạm vi 2 giờ; chưa có form thật.

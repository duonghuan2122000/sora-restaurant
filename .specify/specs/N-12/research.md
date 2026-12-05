# Nghiên cứu N-12

## Dạng phản hồi
- **Quyết định**: `{ "code": "<mã>", "message": "<tiếng Việt>", "errors": { "<trường>": ["..."] } }`; `errors` chỉ có khi `code = validation_failed`. Giữ `message` để tương thích với dạng mặc định của khung.
- **Lý do**: giữ khóa `message`/`errors` giống mặc định (FE N-13 đọc đơn giản), thêm `code` ổn định để phân nhánh.
- **Khác**: bọc trong `{ "error": {...} }` (thừa một tầng); RFC 7807 problem+json (nặng cho nhu cầu hiện tại).

## Cách phủ mọi lỗi
- **Quyết định**: dùng `errors.respond` để chuẩn hóa mọi phản hồi lỗi của route `api` (thêm `code`, thay thông báo mặc định tiếng Anh cho 401/403/404/405/429/5xx), cộng `ApiError` cho lỗi nghiệp vụ.
- **Lý do**: một điểm duy nhất, phủ cả lỗi do khung sinh (404 route, 405, validation).
- **Khác**: chỉ dùng `errors.render::<T>` từng kiểu (bỏ sót lỗi khung).

## Mã lỗi chung
`validation_failed` 422, `unauthenticated` 401, `forbidden` 403, `not_found` 404, `method_not_allowed` 405, `conflict` 409, `too_many_requests` 429, `server_error` 500 (+ mã nghiệp vụ do làn khác thêm, ví dụ `table_closed`).

## Thông báo validation tiếng Anh
- **Quyết định**: bắt buộc `.message("...")` tiếng Việt tại từng field (ghi vào docs); lớp chuẩn hóa không dịch.
- **Lý do**: khung không có bảng dịch toàn cục.

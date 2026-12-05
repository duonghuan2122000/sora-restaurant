# Kế hoạch triển khai: API tải ảnh lên và xác nhận ảnh

**Mã PBI**: N-21 · **Spec**: [spec.md](spec.md)

## Bối cảnh kỹ thuật

- Backend `app/be` (Laravel for Rust 0.1.6), disk mặc định cho ảnh là `s3` (Garage, N-02). Test dùng `storage::fake("s3")` nên không cần Garage.
- Route đặt ở nhóm `web` (`routes/web.rs`, không tiền tố `/api`) vì `/api/*` không có session; handler ở `http/handlers/uploads.rs`.

## Hợp đồng API (đều yêu cầu đăng nhập, session cookie)

### POST /uploads/presign
Body JSON: `purpose` (`logo` | `cover` | `item`), `content_type` (`image/jpeg` | `image/png` | `image/webp`), `size` (1..=5 242 880).
200: `{ "key": "uploads/<purpose>/<uuid>.<ext>", "upload": { "url", "method", "headers": {..} }, "expires_in": 300, "max_size": 5242880 }`.
422 `validation_failed` kèm `errors.<trường>`.

### POST /uploads/confirm
Body JSON: `key`.
- Sai mẫu `uploads/(logo|cover|item)/<uuid>.(jpg|png|webp)` → 422 (`errors.key`).
- File chưa có → 404 `not_found`.
- Đọc kích thước thực tế; > 5 MB → xóa file, 422 (`errors.key`). Đọc tối đa vài byte đầu (magic bytes) để xác định JPEG/PNG/WebP và phải khớp đuôi file; sai → xóa file, 422.
- Hợp lệ: 200 `{ "path": key, "url": disk.url(key), "content_type", "size" }`. Idempotent.

## Quyết định

- Không tin Content-Type/tên file: kiểm byte đầu (JPEG `FF D8 FF`, PNG `89 50 4E 47 0D 0A 1A 0A`, WebP `RIFF....WEBP`).
- Kích thước dùng `storage::size` trước khi đọc, chỉ đọc nội dung khi ≤ 5 MB (đọc bằng `get_with_limit`).
- Key do server sinh (UUID v4), người dùng không đặt đường dẫn → chống path traversal; confirm kiểm lại bằng regex-ish parse tay.
- Chỉ cần đăng nhập (xem Giả định trong spec); phân quyền theo vai trò thêm khi làn A xong.
- Lỗi dùng `ApiError`/`InvalidInput` theo quy ước N-12.

## Cấu trúc file

- `app/be/src/http/handlers/uploads.rs` (mới), `app/be/src/routes/api/uploads.rs` (mới), sửa `handlers/mod.rs`, `routes/api.rs`.
- `app/be/tests/uploads.rs` (mới).
- Cập nhật `docs/yeu-cau-phi-chuc-nang.md` (mục lưu file) mô tả hợp đồng.

## Kiểm thử

Test tích hợp với `storage::fake("s3")`: 401, presign hợp lệ, sai loại, quá cỡ khai báo, confirm thiếu file (404), confirm file hợp lệ, confirm file giả (nội dung sai) bị xóa, confirm file quá 5 MB bị xóa, key sai mẫu.

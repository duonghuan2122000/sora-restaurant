# Plan B-11 (chế độ gọn)

- `app/be/src/config/filesystems.rs`: thêm đĩa `s3_public` (cùng bucket, endpoint = `AWS_PUBLIC_ENDPOINT`, fallback `AWS_ENDPOINT`, `public_url` = `AWS_URL`).
- `app/be/src/http/handlers/uploads.rs`: presign và URL hiển thị dùng `s3_public`; exists/get/put/delete vẫn dùng đĩa nội bộ `s3`.
- `docker-compose.yml`, `app/be/.env.example`: thêm `AWS_PUBLIC_ENDPOINT`, `AWS_URL`; mở cổng 3902.
- `docker/garage`: `[s3_web]` + `bucket website --allow` (đọc công khai), CORS bucket qua aws-cli (`put-bucket-cors`), origin = `FRONTEND_URL`.
- `app/be/tests/uploads.rs`: thêm 2 test hồi quy — presign ký bằng `AWS_PUBLIC_ENDPOINT` (không chứa `garage:3900`), URL hiển thị dựng từ `AWS_URL`.
- `docs/yeu-cau-phi-chuc-nang.md` mục 1.3: bổ sung `AWS_PUBLIC_ENDPOINT`, vai trò `s3_public`, CORS bucket.
- Quyết định: giữ tương thích khi thiếu `AWS_PUBLIC_ENDPOINT` (fallback `AWS_ENDPOINT`); bucket riêng tư `sora-private`/R-08 ngoài phạm vi.
- Rủi ro/BR: FR-001..FR-005; kiểm chứng thật qua Docker/browser chưa chạy được ở môi trường này (không có Docker daemon/agent-browser), ghi ở evidence.

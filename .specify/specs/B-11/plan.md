# Plan B-11 (chế độ gọn)
- `app/be/src/config/filesystems.rs`: thêm đĩa `s3_public` (cùng bucket, endpoint = `AWS_PUBLIC_ENDPOINT`, fallback `AWS_ENDPOINT`, `public_url` = `AWS_URL`).
- `app/be/src/http/handlers/uploads.rs`: presign và URL hiển thị dùng `s3_public`; exists/get/put/delete vẫn dùng đĩa nội bộ `s3`.
- `docker-compose.yml`, `app/be/.env.example`: thêm `AWS_PUBLIC_ENDPOINT`, `AWS_URL`; mở cổng 3902.
- `docker/garage`: `[s3_web]` + `bucket website --allow` (đọc công khai), CORS bucket qua aws-cli (`put-bucket-cors`).
- Ngoài phạm vi: `sora-private`/R-08 (chưa có bucket trong init.sh), ghi nhận để xử lý riêng.

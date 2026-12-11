# B-11 wiki-note
- Đã làm: URL ký tải lên/hiển thị ảnh dùng địa chỉ công khai `AWS_PUBLIC_ENDPOINT` tách khỏi `AWS_ENDPOINT` nội bộ (đĩa `s3_public`).
- Code chính: app/be/src/config/filesystems.rs, app/be/src/http/handlers/uploads.rs, docker-compose.yml, docker/garage/{init.sh,garage.toml,Dockerfile.init}.
- Quyết định: ảnh đọc công khai qua web endpoint Garage (cổng 3902, `AWS_URL=http://sora-media.web.garage.localhost:3902`); CORS bucket đặt bằng aws-cli trong garage-init, origin = FRONTEND_URL.
- Chưa xác minh: chạy docker compose thật (L2/L3), `sora-private` cho R-08 chưa có bucket/URL công khai.
- Wiki nên cập nhật: cong-nghe (lưu trữ ảnh/Garage, biến môi trường).

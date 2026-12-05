# Nghiên cứu N-02

## Garage chạy thử
- **Quyết định**: chạy Garage đơn nút (replication_factor=1, `s3_region = "garage"`, `api_bind_addr` S3 cổng 3900, `s3_web` cổng 3902 cho bucket công khai) bằng binary dựng từ crate `garage` 2.6.0.
- **Lý do**: sandbox không có Docker daemon và host tải binary chính thức bị chặn.
- **Khác**: Docker image `dxflrs/garage` (không dùng được ở đây).

## Đọc công khai
- **Quyết định**: bật `garage bucket website --allow` cho `sora-media`; `AWS_URL` trỏ tới endpoint web (hoặc reverse proxy theo Host = tên bucket). S3 API của Garage không có ACL/policy công khai kiểu AWS.
- **Lý do**: Garage chỉ phục vụ đọc ẩn danh qua web endpoint.

## URL tạm
- **Quyết định**: dùng presigned URL SigV4 của framework (`temporary_url`, `temporary_upload_url`) với path-style và region `garage`.
- **Lý do**: Garage hỗ trợ SigV4 presigned GET/PUT.

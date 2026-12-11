# Lỗi phát hiện: tải logo/ảnh bìa ở màn Thương hiệu không lên được (B-11)

Phát hiện khi chạy bằng `docker compose` (FE `http://localhost:5173`, BE `http://localhost:8000`, Garage `garage:3900`) ngày 2026-12-10.

## Tái hiện

1. Đăng nhập Owner, vào `/admin/brand`, chọn logo PNG (793 byte).
2. FE gọi `POST /uploads/presign` với `{"purpose":"logo","content_type":"image/png","size":793}` → thành công, trả URL tải lên tạm.
3. FE gọi `PUT` lên URL đó:
   `http://garage:3900/sora-media/uploads/logo/<uuid>.png?x-id=PutObject&X-Amz-Algorithm=AWS4-HMAC-SHA256&X-Amz-Credential=...&X-Amz-Expires=299&X-Amz-SignedHeaders=host&X-Amz-Signature=...`
4. Trình duyệt không kết nối được → ảnh không được tải lên, màn Thương hiệu không lưu được logo.

## Vấn đề

- **L1 (chặn, BE + cấu hình docker)**: URL ký sẵn dùng host `garage:3900` — tên service trong mạng docker, lấy từ `AWS_ENDPOINT: http://garage:3900` (`docker-compose.yml`, đĩa `s3` trong `app/be/src/config/filesystems.rs`). Trình duyệt trên máy người dùng không phân giải được `garage`. Chữ ký có `X-Amz-SignedHeaders=host` nên không thể chỉ thay host ở FE sau khi ký.
- **L2 (cần kiểm tra)**: nếu sửa L1 mà `PUT` vẫn lỗi, nghi do Garage chưa cấu hình CORS cho bucket `sora-media` (trình duyệt gửi `PUT` cross-origin từ `localhost:5173`, kèm preflight `OPTIONS`). Chưa xác nhận.
- **L3 (cần kiểm tra)**: sau khi tải lên được, URL hiển thị ảnh (`AWS_URL` để trống) phải trỏ về địa chỉ trình duyệt truy cập được; bucket `sora-media` cũng phải cho đọc công khai hoặc có URL đọc tạm. Chưa xác nhận.

## Hướng sửa gợi ý

- Tách địa chỉ ký URL khỏi địa chỉ BE kết nối: thêm biến công khai (vd. `AWS_PUBLIC_ENDPOINT=http://localhost:3900`) chỉ dùng khi ký URL tải lên/đọc tạm, giữ `AWS_ENDPOINT` nội bộ cho BE.
- Cấu hình CORS bucket `sora-media` trong `docker/garage/init.sh` (cho origin FE, method `PUT`/`GET`).
- Cùng cách xử lý cho `sora-private` (R-08 trả URL tải CSV) vì dùng URL tạm theo cùng cơ chế.
- Bổ sung vào B-10 một bước kiểm tra tải logo thật qua trình duyệt.

## Kết quả sửa (B-11)
L1: đã tách `AWS_PUBLIC_ENDPOINT`. L2: thêm CORS trong `init.sh`. L3: thêm web endpoint Garage + `AWS_URL`. Mới qua `cargo check`; chưa chạy thật qua docker/trình duyệt (môi trường không có docker).

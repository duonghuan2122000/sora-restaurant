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
- L1: đã tách `AWS_PUBLIC_ENDPOINT` (đĩa `s3_public` ký URL tải lên bằng địa chỉ trình duyệt truy cập được; fallback `AWS_ENDPOINT` nếu trống). Đã có test hồi quy `presign_ky_url_bang_dia_chi_cong_khai`.
- L2: `docker/garage/init.sh` đặt CORS bucket `sora-media` cho origin `FRONTEND_URL` (`PUT, GET, HEAD`, header `*`). Đã kiểm chứng bằng trình duyệt thật: preflight `OPTIONS` từ `http://localhost:5173` tới `http://localhost:3900/...` trả 200, `PUT` kế sau trả 200.
- L3: thêm `[s3_web]` cổng 3902 + `garage bucket website --allow sora-media`, `AWS_URL=http://sora-media.web.garage.localhost:3902`; test `url_hien_thi_anh_dung_dia_chi_cong_khai` xác nhận URL hiển thị dùng `AWS_URL`. Đã kiểm chứng bằng trình duyệt thật: `GET http://sora-media.web.garage.localhost:3902/uploads/logo/<uuid>.webp` trả 200, ảnh hiển thị (`naturalWidth > 0`) và còn nguyên sau khi lưu + mở lại `/admin/brand`.
- Đã đồng bộ `docs/yeu-cau-phi-chuc-nang.md` mục 1.3 (`AWS_PUBLIC_ENDPOINT`, đĩa `s3_public`, CORS bucket).
- Đã qua `cargo fmt --check`, `cargo clippy --all-targets -- -D warnings`, `cargo test --test uploads` (11/11), `cargo test --test roles` (4/4); chi tiết ở `evidence/testcases.md`.
- Đã kiểm tra tải logo thật qua Docker Compose (Docker Kiri) + `agent-browser` headless ngày 2026-12-19: `POST /uploads/presign` trả URL `http://localhost:3900/sora-media/uploads/logo/...` (không chứa `garage:3900`), `PUT` 200, `POST /uploads/confirm` 200, ảnh hiển thị từ web endpoint 3902, lưu và mở lại vẫn hiển thị. Ảnh chụp: `evidence/result.png`, chi tiết: `evidence/testcases.md` TC-007.

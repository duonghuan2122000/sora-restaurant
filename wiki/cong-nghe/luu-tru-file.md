---
title: Lưu trữ file (Garage / S3)
date: 2026-12-05
tags: [cong-nghe, luu-tru, garage, s3]
sources: [.specify/specs/N-21/, docs/yeu-cau-phi-chuc-nang.md#13-lưu-file-trên-garage, .specify/specs/N-02/spec.md]
---

# Lưu trữ file (Garage / S3)

Garage dùng như endpoint S3-compatible (cùng cách MinIO mà tài liệu Laravel for Rust nêu), qua filesystem S3, feature `s3`.

## Cấu hình
```dotenv
FILESYSTEM_DISK=s3
AWS_ACCESS_KEY_ID=<key Garage>
AWS_SECRET_ACCESS_KEY=<secret Garage>
AWS_DEFAULT_REGION=garage          # khớp s3_region trong cấu hình Garage
AWS_BUCKET=sora-media
AWS_ENDPOINT=https://s3.sora.internal
AWS_USE_PATH_STYLE_ENDPOINT=true
AWS_URL=https://media.sora.vn      # domain công khai/CDN phục vụ ảnh
```

## Quy tắc dùng
- **Ảnh món, logo, ảnh bìa**: bucket cho phép đọc công khai, URL tạo bằng `storage::disk("s3")?.url(...)` (dùng `AWS_URL`). Framework không tự đổi ACL — quyền đọc do chính sách bucket trên Garage quyết định.
- **File nội bộ** (xuất báo cáo, PDF in QR): bucket riêng tư, phát URL tạm bằng `storage::temporary_url(..., 5.minutes())`.
- **Tải ảnh từ trình duyệt**: dùng `storage::temporary_upload_url` để trình duyệt tải thẳng lên Garage; backend kiểm loại file + kích thước, rồi nén về WebP ≤ 300 KB.

## Đã kiểm chứng với Garage (spike N-02)
Garage 2.6.0 đơn nút, build `app/be/tests/garage_spike.rs` (test `#[ignore]`, cần Garage chạy); bằng chứng ở `.specify/specs/N-02/evidence/`.
- **Tải lên tạm**: `temporary_upload_url` cho URL SigV4 + `PUT` + headers; Garage nhận (cần region `garage`, path-style).
- **URL công khai**: S3 API Garage không có ACL/policy công khai. Bật `garage bucket website --allow sora-media`, phục vụ qua web endpoint `[s3_web]` (cổng 3902, chọn bucket theo Host). `AWS_URL` phải là tên miền/reverse proxy chuyển về web endpoint với Host đúng tên bucket.
- **URL tạm 5 phút** (bucket riêng `sora-private`): đọc được; bỏ chữ ký bị từ chối; URL quá hạn bị từ chối. `X-Amz-Expires` có thể là 299 hoặc 300.
- Hai bucket: `sora-media` (công khai), `sora-private`; một key quyền đọc/ghi cả hai.
- Lưu ý môi trường: Rust 1.99 không cài được trong sandbox spike; build bằng stable 1.97 + `--ignore-rust-version`, cần xác nhận lại với 1.99 ở CI.

## API tải ảnh (N-21)
Hai route nhóm `web` (cần session): `POST /uploads/presign` (kiểm loại JPG/PNG/WebP, 1 byte–5 MB, mục đích logo/cover/item; trả key `uploads/<mục đích>/<uuid>.<đuôi>` + URL PUT tạm 5 phút) và `POST /uploads/confirm` (kiểm key đúng mẫu, file tồn tại → 404, dung lượng thật, byte đầu; sai thì xóa file + 422; đúng trả `path`, `url`, `content_type`, `size`). Chưa nén (N-22), chỉ Owner + Manager (A-04, [[kiem-vai-tro]]). Code `app/be/src/http/handlers/uploads.rs`, test `tests/uploads.rs` dùng `storage::fake("s3")`. Chi tiết: `docs/yeu-cau-phi-chuc-nang.md`.

## Component FE tải ảnh (N-23)
`ImageUploader.vue` (props `purpose`, `modelValue`, `disabled`; emit `update:modelValue`, `uploaded`) + `lib/imageUpload.ts` (`validateImage`, `uploadImage`: presign → PUT bằng XMLHttpRequest để có tiến độ/hủy → confirm). Kiểm loại/dung lượng tại máy trước khi gọi máy chủ; khung xem trước theo mục đích (logo 1:1, cover 16:9, item 4:3). CORS của bucket đã đặt bằng `aws s3api put-bucket-cors` trong `docker/garage/init.sh` (origin = `FRONTEND_URL`, method `PUT, GET, HEAD`); đã kiểm chứng thật ở B-11. Dùng ở B-02, C-08.

## URL công khai tách khỏi địa chỉ nội bộ (B-11)

- `AWS_PUBLIC_ENDPOINT` = địa chỉ S3 mà **trình duyệt** truy cập được (vd. `http://localhost:3900` khi chạy docker; thiếu thì fallback `AWS_ENDPOINT`). Presign tải lên dùng địa chỉ này, còn BE gọi nội bộ vẫn dùng `AWS_ENDPOINT` (vd. `http://garage:3900`).
- Đĩa `s3_public` (`config/filesystems.rs`) cho ảnh công khai; `AWS_URL` là URL hiển thị ảnh qua web endpoint Garage (`http://sora-media.web.garage.localhost:3902`).
- Đã xác minh thật (T007, Docker Kiri + trình duyệt headless): tải logo ở `/admin/brand` → presign trả URL `localhost:3900` (không chứa `garage:3900`), preflight `OPTIONS` 200, `PUT` 200, `confirm` 200, ảnh hiển thị qua cổng 3902 và còn sau khi lưu + mở lại. Bằng chứng `.specify/specs/B-11/evidence/testcases.md` (TC-007), `result.png`. Test hồi quy `tests/uploads.rs`: `presign_ky_url_bang_dia_chi_cong_khai`, `url_hien_thi_anh_dung_dia_chi_cong_khai`.
- Ngoài phạm vi: bucket `sora-private` cho R-08 chưa có URL/bucket công khai.

## Liên quan
[[kien-truc-cong-nghe]] · [[menu-va-da-chi-nhanh]] (ảnh món ≤ 5 MB, nén ≤ 300 KB) · [[ban-va-qr]] (PDF in QR hàng loạt)

## Nén ảnh (N-22)

Trong `confirm`, sau kiểm tra byte đầu, `services::images::normalize` cắt vuông phần giữa, thu nhỏ ≤ 1200 px, nén WebP lossy (chất lượng 82 giảm dần tới 30, rồi thu nhỏ cạnh) cho tới ≤ 300 KB. Kết quả ghi ở key `.webp` (cùng uuid), xóa ảnh gốc khác đuôi; WebP vuông ≤ 300 KB giữ nguyên; ảnh hỏng bị xóa + 422. Dùng crate `image` + `webp` (libwebp, cần trình biên dịch C). Test: `src/services/images.rs` (4 unit), `tests/uploads.rs` (9).

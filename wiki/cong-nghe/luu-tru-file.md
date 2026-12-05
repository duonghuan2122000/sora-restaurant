---
title: Lưu trữ file (Garage / S3)
date: 2026-12-05
tags: [cong-nghe, luu-tru, garage, s3]
sources: [docs/yeu-cau-phi-chuc-nang.md#13-lưu-file-trên-garage]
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

## Điểm chưa chốt
Tài liệu filesystem của Laravel for Rust nêu R2, Spaces, MinIO nhưng **chưa nêu Garage** — cần chạy thử upload, URL công khai, URL tạm với Garage trước khi chốt (spike N-02, xem [[lo-trinh-trien-khai]]).

## Liên quan
[[kien-truc-cong-nghe]] · [[menu-va-da-chi-nhanh]] (ảnh món ≤ 5 MB, nén ≤ 300 KB) · [[ban-va-qr]] (PDF in QR hàng loạt)

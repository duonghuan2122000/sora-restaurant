# Test cases B-11 — Sửa lỗi tải logo/ảnh bìa lên Garage

Ngày chạy: 2026-12-19. Môi trường: Windows, Rust 1.99.1, MariaDB cục bộ (cổng 3307) qua `app/be/.env.testing` (không commit).
TC-007 chạy lại cùng ngày trên Docker Kiri (Docker 27.5.1, Compose v5.2.0) với `docker compose up -d --build` + `migrate-seed`, trình duyệt `agent-browser` 0.45.1 (Chrome 159 headless) — dùng `.env` tạo tại chỗ từ `.env.example` (không commit).

| Mã | Task | Input | Expected | Actual | Kết quả |
|----|------|-------|----------|--------|---------|
| TC-001 | T005 | Ứng dụng cấu hình `AWS_ENDPOINT=http://garage:3900`, `AWS_PUBLIC_ENDPOINT=http://localhost:3900`, `AWS_URL=http://sora-media.web.garage.localhost:3902`; Owner gọi `POST /uploads/presign` (`image/png`, 10 byte) | `upload.url` bắt đầu bằng `http://localhost:3900/sora-media/uploads/item/`, có `X-Amz-Signature=`, không chứa `garage:3900` | `presign_ky_url_bang_dia_chi_cong_khai` pass | PASS |
| TC-002 | T005 | Cùng cấu hình; gọi `storage::disk("s3_public")?.url("uploads/logo/a.png")` | `http://sora-media.web.garage.localhost:3902/uploads/logo/a.png` | `url_hien_thi_anh_dung_dia_chi_cong_khai` pass | PASS |
| TC-003 | T006 | `cargo test --test uploads` (11 test gồm toàn bộ luồng presign/confirm cũ + 2 test mới) | 11/11 pass | 11 passed; 0 failed | PASS |
| TC-004 | T006 | `cargo test --test roles` (kiểm tra quyền vẫn dùng `s3`/`s3_public` fake) | 4/4 pass | 4 passed; 0 failed | PASS |
| TC-005 | T006 | `cargo fmt --check` và `cargo clippy --all-targets -- -D warnings` | Không lỗi, không cảnh báo | fmt OK, clippy Finished không cảnh báo | PASS |
| TC-006 | T006 | `cargo test` toàn bộ backend | Toàn bộ pass | `uploads`, `roles` và các test khác chạy pass; riêng `tests/customer_menu.rs::menu_duoc_cache_va_xoa_khi_doi_gia` panic tại dòng 117 (`Option::unwrap()` trên `None`) — không liên quan B-11 (không sửa code sản phẩm, chạy riêng vẫn lỗi) | FAIL (không liên quan) |
| TC-007 | T007 | Docker Compose thật (Docker Kiri) + `agent-browser` headless: đăng nhập `owner@sora.test`, `/admin/brand`, tải logo PNG, lưu, mở lại xem hiển thị | Logo tải lên Garage thành công và hiển thị lại | `POST /uploads/presign` 200 trả URL `http://localhost:3900/sora-media/uploads/logo/<uuid>.png?...` (không chứa `garage:3900`); preflight `OPTIONS` tới `localhost:3900` 200; `PUT` 200; `POST /uploads/confirm` 200; `GET http://sora-media.web.garage.localhost:3902/uploads/logo/<uuid>.webp` 200, hai thẻ `<img>` đều `naturalWidth > 0`; bấm Lưu thành công, mở lại `/admin/brand` logo vẫn hiển thị (API `/api/brand` trả `logo_url` đúng). Ảnh chụp: `evidence/result.png` | PASS |

## Log tổng kết

```text
$ cargo fmt --check
fmt: OK

$ cargo clippy --all-targets -- -D warnings
    Finished `dev` profile [unoptimized + debuginfo] target(s) in 14.49s

$ cargo test --test uploads
test presign_ky_url_bang_dia_chi_cong_khai ... ok
test url_hien_thi_anh_dung_dia_chi_cong_khai ... ok
... (9 test cũ đều ok)
test result: ok. 11 passed; 0 failed; 0 ignored; 0 measured; 0 filtered out

$ cargo test --test roles
test result: ok. 4 passed; 0 failed; 0 ignored; 0 measured; 0 filtered out
```

TC-007 — trích network capture của `agent-browser` khi tải logo:

```text
POST http://localhost:8000/uploads/presign (Fetch) 200
OPTIONS http://localhost:3900/sora-media/uploads/logo/<uuid>.png?... (Other) 200
PUT http://localhost:3900/sora-media/uploads/logo/<uuid>.png?... (XHR) 200
POST http://localhost:8000/uploads/confirm (Fetch) 200
GET http://sora-media.web.garage.localhost:3902/uploads/logo/<uuid>.webp (Image) 200
```

Ảnh chụp màn hình: `.specify/specs/B-11/evidence/result.png` (trang `/admin/brand` sau khi lưu logo, ảnh hiển thị ở khung Logo và vùng xem trước).
Ghi chú: ảnh bìa dùng cùng cơ chế `ImageUploader`/`purpose=cover`; chưa thao tác riêng trong phiên này.

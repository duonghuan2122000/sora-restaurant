# Test cases B-11 — Sửa lỗi tải logo/ảnh bìa lên Garage

Ngày chạy: 2026-12-19. Môi trường: Windows, Rust 1.99.1, MariaDB cục bộ (cổng 3307) qua `app/be/.env.testing` (không commit).
Docker daemon không khả dụng (`npipe:////./pipe/kiri` không tồn tại) và không có `agent-browser` → TC-007 chưa chạy.

| Mã | Task | Input | Expected | Actual | Kết quả |
|----|------|-------|----------|--------|---------|
| TC-001 | T005 | Ứng dụng cấu hình `AWS_ENDPOINT=http://garage:3900`, `AWS_PUBLIC_ENDPOINT=http://localhost:3900`, `AWS_URL=http://sora-media.web.garage.localhost:3902`; Owner gọi `POST /uploads/presign` (`image/png`, 10 byte) | `upload.url` bắt đầu bằng `http://localhost:3900/sora-media/uploads/item/`, có `X-Amz-Signature=`, không chứa `garage:3900` | `presign_ky_url_bang_dia_chi_cong_khai` pass | PASS |
| TC-002 | T005 | Cùng cấu hình; gọi `storage::disk("s3_public")?.url("uploads/logo/a.png")` | `http://sora-media.web.garage.localhost:3902/uploads/logo/a.png` | `url_hien_thi_anh_dung_dia_chi_cong_khai` pass | PASS |
| TC-003 | T006 | `cargo test --test uploads` (11 test gồm toàn bộ luồng presign/confirm cũ + 2 test mới) | 11/11 pass | 11 passed; 0 failed | PASS |
| TC-004 | T006 | `cargo test --test roles` (kiểm tra quyền vẫn dùng `s3`/`s3_public` fake) | 4/4 pass | 4 passed; 0 failed | PASS |
| TC-005 | T006 | `cargo fmt --check` và `cargo clippy --all-targets -- -D warnings` | Không lỗi, không cảnh báo | fmt OK, clippy Finished không cảnh báo | PASS |
| TC-006 | T006 | `cargo test` toàn bộ backend | Toàn bộ pass | `uploads`, `roles` và các test khác chạy pass; riêng `tests/customer_menu.rs::menu_duoc_cache_va_xoa_khi_doi_gia` panic tại dòng 117 (`Option::unwrap()` trên `None`) — không liên quan B-11 (không sửa code sản phẩm, chạy riêng vẫn lỗi) | FAIL (không liên quan) |
| TC-007 | T007 | Docker Compose thật + trình duyệt headless (`agent-browser`): đăng nhập Owner, `/admin/brand`, tải logo PNG, lưu, mở lại xem hiển thị | Logo tải lên Garage thành công và hiển thị lại | Không chạy được: `docker ps` lỗi kết nối daemon (`open //./pipe/kiri: The system cannot find the file specified`), `agent-browser` không có trong PATH | FAIL (bị chặn — môi trường) |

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

Không có ảnh chụp màn hình (không có thay đổi giao diện; không chạy được trình duyệt).

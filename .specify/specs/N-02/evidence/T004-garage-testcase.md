# Test case T003/T004 — ba khả năng với Garage

File test: `app/be/tests/garage_spike.rs`. Log: `T004-garage-result.log`. Garage 2.6.0 đơn nút, region `garage`, path-style.

| # | Input | Expected | Actual | Kết quả |
|---|-------|----------|--------|---------|
| 1 | `temporary_upload_url(path, 5.minutes())` rồi PUT với đúng method/headers | 2xx, file lưu vào `sora-media` | 2xx | PASS |
| 2 | `disk.url(path)` (AWS_URL = web endpoint của bucket công khai), GET không chữ ký | 200, nội dung đúng | 200, khớp | PASS |
| 3 | `temporary_url(path, 5.minutes())` trên `sora-private` | URL có `X-Amz-Expires` 299–300 | 299 | PASS |
| 4 | GET URL riêng tư bỏ chữ ký | Bị từ chối (4xx) | bị từ chối | PASS |
| 5 | GET URL tạm 5 phút | 200, nội dung đúng | 200, khớp | PASS |
| 6 | URL tạm hạn 1 giây, chờ 3 giây rồi GET | Bị từ chối | bị từ chối | PASS |

Ghi chú: Rust 1.99 không cài được trong sandbox (rustup lỗi), nên build bằng toolchain stable 1.97 với `--ignore-rust-version`; biên dịch và chạy bình thường.
Kết luận: cả ba khả năng chạy được với Garage.

# Bằng chứng test — G-01

**Lệnh chạy**: `cargo fmt --check && cargo clippy --all-targets -- -D warnings && cargo test` (trong `app/be`), MySQL/MariaDB local, DB test `sora_restaurant_test` (`.env.testing`).

- `cargo fmt --check`: qua, không có diff (`evidence/fmt-check.log`).
- `cargo clippy --all-targets -- -D warnings`: qua, không có warning (`evidence/clippy.log`).
- `cargo test`: toàn bộ test suite của `app/be` qua, gồm 9 test mới trong `tests/service_requests.rs` (`evidence/test-run-full.log`).

## Test case mới (`app/be/tests/service_requests.rs`)

| Test | Kịch bản | Kết quả |
|---|---|---|
| `migrate_tao_du_cot_service_requests` | Migration tạo đủ cột bảng `service_requests` | ok |
| `khach_goi_nhan_vien_thanh_cong` | Gửi yêu cầu hợp lệ → 201, `status=pending` | ok |
| `gui_trung_loai_dang_mo_bi_tu_choi` | Gửi lại cùng loại khi yêu cầu trước còn mở → 409 `duplicate_request` (FR-002) | ok |
| `loai_khac_nhau_khong_chan_lan_nhau` | Loại khác nhau trên cùng bàn không chặn nhau | ok |
| `gui_lai_trong_30_giay_sau_khi_da_xu_ly_xong_bi_tu_choi` | Gửi lại cùng loại trong 30s sau khi đã xử lý xong → 429 `request_cooldown` (FR-003) | ok |
| `gui_lai_sau_30_giay_duoc_chap_nhan` | Gửi lại sau 30s (dùng `app.travel`) → 201 | ok |
| `phien_da_dong_bi_tu_choi` | Phiên `closed` → 409 `session_closed` (FR-005) | ok |
| `token_khong_hop_le_tra_loi_rieng` | Token không tồn tại → 404 `invalid_session_token` (FR-005) | ok |
| `vuot_rate_limit_chung_bi_tu_choi` | Vượt rate limit chung (10 lượt/5 phút, tính cả lượt bị chặn trùng) → 429 `too_many_requests` (FR-004) | ok |

## Lưu ý kỹ thuật phát hiện trong lúc chạy test (không phải phần việc của G-01, chỉ ghi nhận)

- Framework cache fingerprint của `refresh_database` theo build-time macro, nhưng `cargo` có thể bỏ qua biên dịch lại một số unit nếu chỉ `touch` file không đổi nội dung (checksum-based fingerprint) — phải `cargo clean -p sora-restaurant-be` một lần khi thêm migration mới mà `cargo test` không thấy bảng mới.
- `rate_limit::check`/`hit` không tăng dần đúng như mong đợi khi phối hợp với `app.travel` (cơ chế giống leaky-bucket, "refill" dần theo thời gian) — dùng `rate_limit::attempt` (tính mọi lượt, không phân biệt thành công/thất bại) phù hợp hơn với yêu cầu "rate limit chung" của G-01.
- Cột `created_at` phải insert bằng `laravel::now()` (bind qua `db::query!`), không dùng SQL `NOW()`, để `app.travel` trong test ảnh hưởng đúng tới so sánh thời gian ở server.

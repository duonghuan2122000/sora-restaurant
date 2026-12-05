# Test case N-12 (T005–T008)

Log: `T010-result.log` (cargo test, toàn bộ PASS; `cargo fmt --check` và `cargo clippy --all-targets` sạch). Chạy bằng toolchain stable 1.97 + `--ignore-rust-version` vì 1.99 không cài được trong môi trường này.

| Test | Input | Expected | Actual |
|---|---|---|---|
| tests/errors.rs duong_dan_khong_ton_tai | GET /api/khong-co | 404, code=not_found, message "Không tìm thấy." | PASS |
| sai_phuong_thuc | POST /api/health | 405, code=method_not_allowed | PASS |
| chua_dang_nhap | GET /auth/me (Accept json) | 401, code=unauthenticated, "Bạn chưa đăng nhập." | PASS |
| loi_nhap_lieu | POST /auth/login `{}` | 422, validation_failed, errors.email[0] | PASS |
| unit: loi_nghiep_vu | ApiError::abort(409,"table_closed",..) | giữ mã + thông báo riêng | PASS |
| unit: ham_dung_san | forbidden/conflict/not_found | mã chung đúng | PASS |
| unit: loi_nhap_lieu_theo_truong | InvalidInput 2 thông báo/1 trường | errors.email = mảng 2 | PASS |
| unit: loi_he_thong | Error::msg("SELECT ...") | 500, server_error, không lộ "SELECT" | PASS |

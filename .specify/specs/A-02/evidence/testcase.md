# Test case: A-02 — Giới hạn số lần đăng nhập sai

Chạy: `cd app/be && cargo test --test auth_throttle` (MySQL/MariaDB thật, `.refresh_database()`, cache `memory`). Log: `evidence/auth-throttle-tests-result.log`.

| # | Test | Đầu vào | Kỳ vọng | Kết quả |
|---|------|---------|---------|---------|
| 1 | fifth_failure_is_normal_then_even_the_right_password_is_locked | 5 lần sai từ IP X, rồi mật khẩu đúng | 5 × 422 `invalid_credentials`; lần 6 → 429 `too_many_requests`, có `Retry-After`, message có "giây" | PASS |
| 2 | lock_lifts_once_an_attempt_is_given_back | bị khóa, `travel(3 phút)` | 429 → 200 | PASS |
| 3 | successful_login_resets_the_account_counter | 4 sai, 1 đúng, 5 sai, đúng | đúng lần đầu 200; sau 5 sai mới bị 429 | PASS |
| 4 | lock_is_scoped_to_account_and_ip | A khóa ở IP X; A từ IP Y; B từ IP X | Y: 200, B: 200 | PASS |
| 5 | ip_is_locked_after_twenty_failures_across_accounts | 5 tài khoản × 4 sai từ IP X | tài khoản khác từ X → 429; từ Y → 200 | PASS |
| 6 | unknown_account_is_locked_the_same_way | 5 sai với tài khoản không tồn tại | lần 6 → 429 | PASS |
| 7 | login_spelling_variants_share_one_counter | 3 sai "thu@…", 2 sai " THU@… " | "Thu@Sora.Test" → 429 | PASS |
| 8 | invalid_input_is_not_counted | 6 lần thiếu password | 6 × 422 `validation_failed`, sau đó đăng nhập đúng 200 | PASS |

Kiểm tra thêm: `cargo fmt --check`, `cargo clippy --all-targets -- -D warnings`, `cargo test` toàn bộ (`evidence/full-suite-result.log`, gồm 10 test A-01 trong `tests/auth.rs`) đều PASS.

Không có ảnh chụp màn hình: hạng mục chỉ có API JSON, bằng chứng là log test.

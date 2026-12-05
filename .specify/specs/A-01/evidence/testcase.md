# Test case: A-01 — Đăng nhập, đăng xuất, thông tin người đang đăng nhập

Chạy: `cd app/be && cargo test --test auth` (MySQL thật, `.refresh_database()`). Kết quả log: `evidence/auth-tests-result.log`.

| # | Test | Đầu vào | Kỳ vọng | Kết quả |
|---|------|---------|---------|---------|
| 1 | me_requires_login | GET /auth/me không phiên | 401 | PASS |
| 2 | login_me_logout_flow | login bằng email, me, logout, me | 200, 204, 401 | PASS |
| 3 | wrong_password_is_rejected | sai mật khẩu | 422, code invalid_credentials, thông báo chung | PASS |
| 4 | unknown_account_gets_the_same_error_as_a_wrong_password | email không tồn tại | 422 cùng thông báo | PASS |
| 5 | login_accepts_phone_number | "090 123 4567" | 200, phone đúng | PASS |
| 6 | inactive_account_cannot_log_in | active=false, mật khẩu đúng | 422 invalid_credentials | PASS |
| 7 | me_lists_assigned_branches | user có 1 chi nhánh, station bar | branches.0.code, station | PASS |
| 8 | me_returns_empty_branch_list_when_none_assigned | không có chi nhánh | branches = [] | PASS |
| 9 | deactivating_an_account_ends_its_existing_session | đăng nhập rồi active=false | me 401 | PASS |
| 10 | only_the_frontend_origin_is_allowed_by_cors | Origin FE / lạ | CORS đúng | PASS |

Kiểm tra thêm: `cargo fmt --check`, `cargo clippy --all-targets -- -D warnings`, `cargo test` toàn bộ (`evidence/full-suite-result.log`) đều PASS.

Không có ảnh chụp màn hình: hạng mục chỉ có API JSON, bằng chứng là log test.

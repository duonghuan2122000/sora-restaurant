# Test case: A-04 — Middleware kiểm vai trò

Chạy: `cd app/be && cargo test --test roles` (MySQL 8 thật, `.refresh_database()`) và `cargo test --lib roles` (unit). Log: `evidence/roles-tests-result.log`, toàn bộ: `evidence/full-suite-result.log`.

| # | Test | Đầu vào | Kỳ vọng | Thực tế | Kết quả |
|---|------|---------|---------|---------|---------|
| 1 | roles::owner_va_manager_duoc_qua | owner, manager gọi POST /uploads/presign | 200 | 200 | PASS |
| 2 | roles::staff_va_kitchen_bi_403 | staff, kitchen gọi presign + confirm | 403, code `forbidden`, thông báo tiếng Việt | đúng | PASS |
| 3 | roles::khach_chua_dang_nhap_bi_401 | không phiên | 401, code `unauthenticated` | đúng | PASS |
| 4 | roles::tai_khoan_bi_khoa_giua_phien_bi_401 | manager đăng nhập rồi active=false | 401 | 401 | PASS |
| 5 | http::middleware::roles::tests::bang_phan_quyen_theo_nhom (unit) | 4 vai trò × 5 nhóm OWNER/MANAGEMENT/SERVICE/KITCHEN/STAFF_ANY | đúng bảng docs/nghiep-vu.md mục 2 | đúng | PASS |
| 6 | http::middleware::roles::tests::vai_tro_la_luon_bi_tu_choi (unit) | "", admin, Owner, guest | luôn từ chối | đúng | PASS |
| 7 | tests/uploads.rs (hồi quy) | user test đổi sang role owner | các test cũ vẫn qua | 9/9 | PASS |

Kiểm tra thêm: `cargo fmt --check`, `cargo clippy --all-targets -- -D warnings`, `cargo test` toàn bộ đều PASS.

Không có ảnh chụp màn hình: hạng mục chỉ có API JSON, bằng chứng là log test.

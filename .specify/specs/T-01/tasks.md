# Tasks: T-01

- [x] T001 Đọc `app/be/tests/auth.rs` và `app/be/tests/auth_throttle.rs` để nắm pattern `app.travel(...)`, `assert_unauthorized()`, `with_cookies_from(...)`.
- [x] T002 Thêm test `expired_session_is_rejected` trong `app/be/tests/auth.rs`: đăng nhập → `/auth/me` → 200; `app.travel(121.minutes())`; gọi lại `/auth/me` bằng cookie cũ → 401 `unauthenticated`, không dùng lại được API khác bằng session đó.
- [x] T003 Rà soát test có sẵn `deactivating_an_account_ends_its_existing_session` trong `app/be/tests/auth.rs` — xác nhận vẫn đúng hành vi A-09 (khóa tài khoản giữa phiên → session cũ 401), không cần viết thêm vì đã phủ yêu cầu FR-002.
- [x] T004 Chạy `cargo test -p app --test auth 2>&1 | tail -40`, ghi log vào `.specify/specs/T-01/evidence/cargo-test-auth.log`, trích dòng tổng kết (`test result: ...`) làm bằng chứng.
- [x] T005 Ghi `.specify/specs/T-01/wiki-note.md` (≤ 25 dòng) tóm tắt: đã thêm test nào, file nào, quyết định dùng `app.travel` thay vì sửa DB trực tiếp, trang wiki nên cập nhật.

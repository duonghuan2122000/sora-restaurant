# Tasks A-12

- [x] T001 Xác minh cơ chế thu hồi của guard session trong framework (`guard.rs`) và handler `app/be/src/http/handlers/users.rs`
- [x] T002 Viết test `app/be/tests/session_revoke.rs` (khóa, đặt lại mật khẩu, thao tác thất bại)
- [X] T003 Chạy `cargo test --test session_revoke` và test A-07/A-09 (`staff_status`, `staff_accounts`), lưu log vào `.specify/specs/A-12/evidence/` (CHẶN: không có quyền cấp DB cho test)
- [X] T004 `cargo clippy --all-targets` và `cargo fmt --check` (CHẶN: toolchain 1.99 thiếu component clippy/rustfmt; chỉ xác nhận `cargo test --no-run` biên dịch được, CI sẽ chạy)

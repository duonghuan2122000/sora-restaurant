# Danh sách Task: Giới hạn số lần đăng nhập sai

**Mã PBI**: A-02
**Nguồn**: plan.md, spec.md, research.md, contracts/auth-login-throttle.md

## Pha 1: Setup

- [X] T001 Cấu hình môi trường test MySQL theo app/be/CLAUDE.md (`app/be/.env.testing`, không commit) và chạy `cargo test --test auth` làm mốc

## Pha 2: Foundational

- [X] T002 Chuẩn hóa lỗi `TooManyAttempts` trong app/be/src/http/error.rs: code `too_many_requests`, thông báo kèm số giây, giữ header `Retry-After`/`X-RateLimit-*` của phản hồi gốc

## Pha 3: User Story 1 - Khóa tạm theo tài khoản + IP và theo IP (Ưu tiên: P1)

**Mục tiêu**: kịch bản chấp nhận 1–6 của spec.
**Tiêu chí kiểm thử độc lập**: `cargo test --test auth_throttle` qua.

- [X] T003 [US1] Viết test kịch bản 1–6 + biên (tài khoản không tồn tại, chuẩn hóa login, lỗi validate không đếm) tại app/be/tests/auth_throttle.rs
- [X] T004 [US1] Đổi `login` sang `ValidRequest<Login>`, thêm `check` 2 khóa (`login:<login>|<ip>` 5/15', `login-ip:<ip>` 20/15'), `hit` khi thất bại, `clear` khóa cặp khi thành công tại app/be/src/http/handlers/auth.rs

## Pha cuối: Polish & Cross-cutting

- [X] T005 [P] Ghi chính sách khóa đăng nhập và bỏ "giới hạn đã biết" về `Retry-After` trong docs/yeu-cau-phi-chuc-nang.md
- [X] T006 Chạy `cargo fmt --check`, `cargo clippy --all-targets -- -D warnings`, `cargo test`; lưu log + testcase.md vào .specify/specs/A-02/evidence/

## Sơ đồ phụ thuộc

T001 → T002 → T003 → T004 → T006; T005 độc lập.

## Chiến lược triển khai

- MVP: User Story 1 (toàn bộ hạng mục).
- Song song: T005 làm cùng lúc T002–T004.

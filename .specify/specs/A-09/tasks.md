# Danh sách Task: Khóa/mở tài khoản, đặt lại mật khẩu

**Mã PBI**: A-09
**Nguồn**: plan.md, spec.md, research.md, data-model.md, contracts/, quickstart.md

## Pha 1: Setup

- [X] T001 Xác nhận không cần migration; chuẩn bị DB test riêng (`sora_a09_test`) và `.env.testing` cục bộ tại app/be/

## Pha 2: Foundational

- [X] T002 Viết hàm dùng chung `load_manageable` (tìm người, Owner 404 / Manager 403, Manager chỉ staff/kitchen, chặn mục tiêu owner, chặn tự thao tác) + kiểu `ResetPassword` tại app/be/src/http/handlers/users.rs

## Pha 3: User Story 1 - Khóa/mở tài khoản (Ưu tiên: P1)

**Mục tiêu**: khóa khiến nhân viên không đăng nhập được; mở khóa phục hồi; có nhật ký.
**Tiêu chí kiểm thử độc lập**: khóa staff rồi đăng nhập bị từ chối, mở khóa đăng nhập lại được.

- [X] T003 [US1] Viết handler `deactivate`, `activate` (idempotent, nhật ký `user.deactivate`/`user.activate`) tại app/be/src/http/handlers/users.rs
- [X] T004 [US1] Đăng ký `POST /users/{user}/deactivate` và `/activate` tại app/be/src/routes/web.rs

## Pha 4: User Story 2 - Đặt lại mật khẩu (Ưu tiên: P1)

**Mục tiêu**: đặt mật khẩu mới, mật khẩu cũ mất hiệu lực, có nhật ký không chứa mật khẩu.
**Tiêu chí kiểm thử độc lập**: đăng nhập bằng mật khẩu mới thành công, mật khẩu cũ thất bại.

- [X] T005 [US2] Viết handler `reset_password` (validate >= 8, băm, xoay remember_token, nhật ký `user.reset_password`) tại app/be/src/http/handlers/users.rs
- [X] T006 [US2] Đăng ký `POST /users/{user}/password` tại app/be/src/routes/web.rs
- [X] T007 [US1] [US2] Test tích hợp các kịch bản chấp nhận 1–10 và trường hợp biên tại app/be/tests/staff_status.rs

## Pha cuối: Polish & Cross-cutting

- [X] T008 [P] Ghi ngắn API khóa/mở/đặt lại mật khẩu vào docs/yeu-cau-phi-chuc-nang.md
- [X] T009 Chạy `cargo fmt --check`, `cargo clippy --all-targets -- -D warnings`, `cargo test`; lưu log và file test case vào .specify/specs/A-09/evidence/

## Sơ đồ phụ thuộc

T001 → T002 → US1 (T003, T004) → US2 (T005, T006) → T007 → T008/T009. Các story dùng chung `users.rs` nên làm tuần tự.

## Chiến lược triển khai

- MVP: User Story 1; US2 ngay sau trong cùng hạng mục.
- T008 chạy song song được với T007 (khác file).

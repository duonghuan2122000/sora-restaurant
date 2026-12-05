# Danh sách Task: Middleware kiểm vai trò

**Mã PBI**: A-04
**Nguồn**: plan.md, spec.md, research.md, quickstart.md

## Pha 1: Setup

- [X] T001 Chuẩn bị DB test MySQL và `app/be/.env.testing` (không commit) để chạy `cargo test`

## Pha 2: Foundational

- [X] T002 Tạo `app/be/src/http/middleware/roles.rs`: enum `Role`, `Role::parse`, hàm `allows`, hằng `OWNER`/`MANAGEMENT`/`SERVICE`/`KITCHEN`/`STAFF_ANY`, khai báo `pub mod roles` trong `app/be/src/http/middleware/mod.rs`

## Pha 3: User Story 1 - Khai báo vai trò theo nhóm route (Ưu tiên: P1)

**Mục tiêu**: chặn 401/403 trước handler theo vai trò khai báo ở nhóm route.
**Tiêu chí kiểm thử độc lập**: `cargo test --test roles` qua.

- [X] T003 [US1] Viết middleware `require_roles` (401 chưa đăng nhập, 403 `forbidden` sai/lạ vai trò) trong `app/be/src/http/middleware/roles.rs`, kèm test unit bảng `allows`
- [X] T004 [US1] Gắn `require_roles(MANAGEMENT)` cho nhóm `/uploads/*` trong `app/be/src/routes/web.rs`
- [X] T005 [US1] Viết test tích hợp `app/be/tests/roles.rs`: owner/manager qua (không 401/403), staff/kitchen 403 `forbidden`, khách 401, tài khoản bị khóa giữa phiên 401 (vai trò lạ 403 kiểm bằng unit test vì cột `role` là enum)

## Pha cuối: Polish & Cross-cutting

- [X] T006 Chạy `cargo fmt --check`, `cargo clippy --all-targets -- -D warnings`, `cargo test`; lưu log và `testcase.md` vào `.specify/specs/A-04/evidence/`
- [X] T007 [P] Cập nhật `docs/yeu-cau-phi-chuc-nang.md` (cách khai báo vai trò, uploads chỉ Owner+Manager)

## Sơ đồ phụ thuộc

T001 → T002 → T003 → T004 → T005 → T006; T007 song song sau T004.

## Chiến lược triển khai

- MVP đề xuất: User Story 1 (duy nhất).
- Ví dụ song song: T007 làm cùng lúc T005/T006.

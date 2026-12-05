# Danh sách Task: Kiểm chi nhánh được giao

**Mã PBI**: A-05
**Nguồn**: plan.md, spec.md, research.md, quickstart.md

## Pha 1: Setup

- [X] T001 Khai báo module `branches` trong app/be/src/http/middleware/mod.rs

## Pha 2: Foundational

- [X] T002 Viết `branch_access`, `BranchScope`, `branch_scope`, `is_owner` + unit test tại app/be/src/http/middleware/branches.rs

## Pha 3: User Story 1 - Chặn truy cập chi nhánh không được giao (Ưu tiên: P1)

**Mục tiêu**: route có `{branch}` chỉ cho Owner hoặc người được giao.
**Tiêu chí kiểm thử độc lập**: staff chi nhánh A đọc chi nhánh B → 403.

- [X] T003 [US1] Viết middleware `require_branch` (đọc `Params<BranchParam>`) tại app/be/src/http/middleware/branches.rs
- [X] T004 [US1] Thêm handler `branch` trả `{id, code, name, station}` tại app/be/src/http/handlers/auth.rs
- [X] T005 [US1] Đăng ký `GET /auth/branches/{branch}` với `require_roles(STAFF_ANY)` + `require_branch` tại app/be/src/routes/web.rs
- [X] T006 [US1] Test tích hợp các kịch bản chấp nhận 1–6 và trường hợp biên (404 owner, 403 không lộ tồn tại, gỡ giao giữa phiên, id không phải số, `branch_scope`) tại app/be/tests/branches_access.rs

## Pha cuối: Polish & Cross-cutting

- [X] T007 Ghi cách khai báo kiểm chi nhánh vào docs/yeu-cau-phi-chuc-nang.md
- [X] T008 Chạy `cargo fmt --check`, `cargo clippy --all-targets -- -D warnings`, `cargo test`; lưu log vào .specify/specs/A-05/evidence/

## Sơ đồ phụ thuộc

T001 → T002 → T003 → T004 → T005 → T006 → T007/T008. Chỉ một user story.

## Chiến lược triển khai

- MVP: User Story 1 (toàn bộ hạng mục).
- T007 chạy song song được với T006 (khác file).

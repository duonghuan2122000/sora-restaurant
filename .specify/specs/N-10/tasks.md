# Danh sách Task: Nhật ký thao tác (audit log)

**Mã PBI**: N-10
**Nguồn**: plan.md, spec.md, data-model.md, research.md, quickstart.md

## Pha 1: Setup

- [X] T001 Xác nhận MySQL test chạy được và `cargo test users_and_user_branches` qua (nền N-09) tại `app/be`

## Pha 2: Foundational

- [X] T002 Tạo migration bảng `audit_logs` (FK nullable `null_on_delete`, JSON `before`/`after`, `at` mặc định hiện tại, chỉ mục `(branch_id, at)` và `(entity, entity_id)`) tại `app/be/database/migrations/2026_12_05_000007_create_audit_logs_table.rs`

## Pha 3: User Story 1 - Ghi nhật ký bằng hàm dùng chung (Ưu tiên: P1)

**Mục tiêu**: tính năng khác gọi một hàm để ghi nhật ký.
**Tiêu chí kiểm thử độc lập**: `cargo test audit_logs` qua.

- [X] T003 [US1] Tạo `AuditEntry` (builder) và `audit::record` tại `app/be/src/audit.rs`, khai báo `pub mod audit` trong `app/be/src/lib.rs`
- [X] T004 [US1] Viết test cột/bảng, ghi và đọc lại before/after (có tiếng Việt), không before/after, không chi nhánh, giữ dòng khi xóa user/chi nhánh, từ chối action/entity rỗng tại `app/be/tests/audit_logs.rs`

## Pha cuối: Polish & Cross-cutting

- [X] T005 `cargo fmt --check`, `cargo clippy --all-targets`, `cargo test` đều qua tại `app/be`
- [X] T006 Lưu bằng chứng test (file test case + ảnh/kết quả chạy) vào `.specify/specs/N-10/evidence/`

## Sơ đồ phụ thuộc

T002 → T003 → T004 → T005 → T006.

## Chiến lược triển khai

MVP là toàn bộ US1 (chỉ có một story).

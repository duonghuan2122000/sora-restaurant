# Danh sách Task: Khu vực của chi nhánh

**Mã PBI**: D-01
**Nguồn**: plan.md, spec.md, data-model.md, contracts/areas.md, research.md

## Pha 1: Setup

- [X] T001 Kiểm môi trường test: MySQL test DB, `app/be/.env.testing`, `cargo test` chạy được

## Pha 2: Foundational

- [X] T002 Tạo migration `app/be/database/migrations/2026_12_05_000009_create_areas_table.rs` theo data-model.md
- [X] T003 [P] Tạo `app/be/src/services/areas.rs` (clean_name, name_key, count_tables, kiểm danh sách thứ tự, test đơn vị) và đăng ký trong `app/be/src/services/mod.rs`

## Pha 3: User Story 1 - Quản lý khu vực của chi nhánh (Ưu tiên: P1)

**Mục tiêu**: thêm, xem, đổi tên, sắp xếp, xóa khu vực theo chi nhánh, đúng quyền.
**Tiêu chí kiểm thử độc lập**: `cargo test --test areas` qua.

- [X] T004 [US1] Viết test tích hợp `app/be/tests/areas.rs` cho các kịch bản chấp nhận 1–7 và trường hợp biên
- [X] T005 [US1] Tạo `app/be/src/http/handlers/areas.rs` (index, store, update, reorder, destroy, ghi nhật ký) và đăng ký trong `app/be/src/http/handlers/mod.rs`
- [X] T006 [US1] Đăng ký route trong `app/be/src/routes/web.rs` (MANAGEMENT + require_branch)

## Pha cuối: Polish & Cross-cutting

- [X] T007 `cargo fmt --check`, `cargo clippy --all-targets`, `cargo test` toàn bộ; lưu bằng chứng vào `.specify/specs/D-01/evidence/`
- [X] T008 Đồng bộ `docs/nghiep-vu.md` mục 8 (cột `name_key`)

## Sơ đồ phụ thuộc

T001 → T002 → T004/T005 → T006 → T007 → T008. T003 song song với T002.

## Chiến lược triển khai

MVP là cả User Story 1 (chỉ có một story).

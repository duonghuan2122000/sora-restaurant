# Danh sách Task: Lưu trữ người dùng và phân công chi nhánh

**Mã PBI**: N-09
**Nguồn**: plan.md, spec.md, data-model.md, research.md, quickstart.md

## Pha 1: Setup

- [X] T001 Bảo đảm có MySQL test chạy được và `app/be/.env.testing` (theo `app/be/CLAUDE.md`).

## Pha 2: Foundational

*(Không có)*

## Pha 3: User Story 1 - Bảng users mở rộng và user_branches (Ưu tiên: P1)

**Mục tiêu**: Có cột role/phone/active và bảng phân công đúng data-model.md.
**Tiêu chí kiểm thử độc lập**: migrate DB sạch, đối chiếu cột; `cargo test` qua.

- [X] T002 [US1] Tạo `app/be/database/migrations/2026_12_05_000005_alter_users_add_role_phone_active.rs`: alter `users` thêm `phone` nullable unique, `role` enum default staff, `active` default true, đổi `email` thành nullable (giữ unique).
- [X] T003 [US1] Tạo `app/be/database/migrations/2026_12_05_000006_create_user_branches_table.rs` theo data-model.md.
- [X] T004 [US1] Cập nhật `app/be/src/models/user.rs` (thêm phone, role, active; email Option) và sửa chỗ dùng nếu biên dịch lỗi.
- [X] T005 [US1] Viết `app/be/tests/users_and_user_branches.rs` phủ kịch bản 1–7 của spec; lưu test case vào `.specify/specs/N-09/evidence/`.
- [X] T006 [US1] Chạy `migrate:rollback` rồi `migrate`, lưu log vào evidence.

## Pha cuối: Polish & Cross-cutting

- [X] T007 `cargo fmt --check`, `cargo clippy --all-targets` qua.
- [X] T008 `cargo test` toàn bộ qua, lưu log vào evidence.
- [X] T009 Cập nhật wiki (sora-wiki) và `docs/lo-trinh.md` (✅ N-09, tick mục 10).

## Sơ đồ phụ thuộc

T001 → T002 → T003 → T004 → T005 → T006 → T007/T008 → T009.

## Chiến lược triển khai

MVP: toàn bộ US1 (duy nhất).

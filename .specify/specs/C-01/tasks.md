# Danh sách Task: Danh mục thực đơn

**Mã PBI**: C-01
**Nguồn**: plan.md, spec.md, data-model.md, contracts/api.md, research.md

## Pha 1: Setup

- [X] T001 Thiết lập môi trường test riêng: `app/be/.env.testing` (gitignore) trỏ DB `sora_c01_test`, `CARGO_BUILD_BUILD_DIR` riêng; xác nhận `cargo test --test branches_access` chạy được

## Pha 2: Foundational

- [X] T002 Migration `categories` tại `app/be/database/migrations/2026_12_05_000008_create_categories_table.rs` (theo data-model.md)
- [X] T003 [P] Service thuần `app/be/src/services/categories.rs`: chuẩn hóa/kiểm tên, kiểm khung giờ `HH:MM`, `ensure_deletable(item_count)`, `count_items` (trả 0, ghi chú C-03) + unit test; khai báo trong `app/be/src/services/mod.rs`

## Pha 3: User Story 1 - Owner thêm, xem, sửa, ẩn danh mục (Ưu tiên: P1)

**Mục tiêu**: FR-001..006, 009.
**Tiêu chí kiểm thử độc lập**: kịch bản chấp nhận 1–4, 9.

- [X] T004 [US1] Handler `index/show/store/update` tại `app/be/src/http/handlers/categories.rs` (+ `mod.rs`), ghi audit
- [X] T005 [US1] Route nhóm `require_roles(OWNER)` trong `app/be/src/routes/web.rs`
- [X] T006 [US1] Test tích hợp `app/be/tests/categories.rs`: thêm/sửa/ẩn/xem, trùng tên, tên rỗng/dài, khung giờ sai, 404

## Pha 4: User Story 2 - Xóa danh mục an toàn (Ưu tiên: P1)

**Mục tiêu**: FR-007, 008.
**Tiêu chí kiểm thử độc lập**: kịch bản 5, 6.

- [X] T007 [US2] Handler `destroy` (xóa mềm, 409 `category_not_empty`) trong `app/be/src/http/handlers/categories.rs`, route DELETE
- [X] T008 [US2] Test xóa thành công, dùng lại tên sau khi xóa, quy tắc còn món (unit trên `ensure_deletable`)

## Pha 5: User Story 3 - Phân quyền (Ưu tiên: P1)

**Tiêu chí kiểm thử độc lập**: kịch bản 7, 8.

- [X] T009 [US3] Test manager/staff/kitchen 403 trên mọi thao tác, chưa đăng nhập 401 trong `app/be/tests/categories.rs`

## Pha cuối: Polish & Cross-cutting

- [X] T010 `cargo fmt --check`, `cargo clippy --all-targets`, `cargo test` qua; lưu log vào `.specify/specs/C-01/evidence/`
- [X] T011 Cập nhật `docs/` nếu cần

## Sơ đồ phụ thuộc

T001 → T002 → (T003 song song) → US1 → US2 → US3 → Polish.

## Chiến lược triển khai

MVP: US1; sau đó US2, US3 (cùng file test).

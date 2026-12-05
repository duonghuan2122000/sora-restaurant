# Danh sách Task: Lưu trữ món ăn của menu chung

**Mã PBI**: C-03
**Nguồn**: plan.md, spec.md, data-model.md, research.md

## Pha 1: Setup

- [X] T001 Kiểm tra môi trường build/test: `cd app/be && cargo build`, xác nhận có MySQL cho `cargo test` (ghi kết quả vào `.specify/specs/C-03/evidence/`)

## Pha 2: Foundational

- [X] T002 Tạo migration `app/be/database/migrations/2026_12_05_000009_create_menu_items_table.rs` theo data-model.md (tiền bigint unsigned, `deleted_at`, chỉ mục)

## Pha 3: User Story 1 - Lưu món, xóa mềm (Ưu tiên: P1)

**Mục tiêu**: món lưu đúng, xóa mềm, tên không trùng trong danh mục.
**Tiêu chí kiểm thử độc lập**: test trong `app/be/tests/menu_items.rs`.

- [X] T003 [US1] Tạo `app/be/src/services/menu_items.rs`: struct `MenuItem`, hằng trạm/trạng thái/nhãn, `name_taken`, `soft_delete`, `find` (bỏ qua món đã xóa); khai báo trong `app/be/src/services/mod.rs`
- [X] T004 [US1] Viết test tích hợp `app/be/tests/menu_items.rs`: lưu món với giá nguyên, xóa mềm ẩn khỏi truy vấn thường, trùng tên (không phân biệt hoa thường) chỉ tính món chưa xóa, giá âm bị từ chối

## Pha 4: User Story 2 - Danh mục còn món không xóa được (Ưu tiên: P1)

**Mục tiêu**: `count_items` đếm thật; xóa danh mục còn món → 409 `category_not_empty`.
**Tiêu chí kiểm thử độc lập**: test trong `app/be/tests/menu_items.rs` (đăng nhập owner, DELETE `/menu/categories/{id}`).

- [X] T005 [US2] Sửa `count_items` trong `app/be/src/services/categories.rs` đếm `menu_items` chưa xóa của danh mục
- [X] T006 [US2] Thêm test tích hợp `app/be/tests/menu_items.rs`: còn món → 409 `category_not_empty`; chỉ còn món xóa mềm → 204; không món → 204

## Pha cuối: Polish

- [X] T007 `cd app/be && cargo fmt --check && cargo clippy --all-targets && cargo test`, lưu log vào `.specify/specs/C-03/evidence/`
- [X] T008 Cập nhật `docs/nghiep-vu.md` nếu cần (không đổi nghiệp vụ dự kiến)

## Sơ đồ phụ thuộc

T001 → T002 → T003 → T004; T002 → T005 → T006; T007 sau cùng.

## Chiến lược triển khai

MVP: US1 + US2 (cả hai nhỏ, làm liền).

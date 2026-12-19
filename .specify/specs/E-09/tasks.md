# Danh sách Task: Khung giờ bán riêng chi nhánh: API + UI

**Mã PBI**: E-09
**Nguồn**: plan.md, spec.md

## Pha 1: Setup

- [X] T001 Tạo migration `app/be/database/migrations/2026_12_19_000002_alter_branch_item_overrides_add_hours.rs` thêm `time_from`, `time_to` (varchar nullable) vào `branch_item_overrides`

## Pha 2: Foundational

- [X] T002 Cập nhật `app/be/src/services/effective_menu.rs`: lấy khung giờ hiệu lực `COALESCE(o.time_from, m.time_from)` / `COALESCE(o.time_to, m.time_to)` trong truy vấn menu hiệu lực

## Pha 3: User Story 1 - API khung giờ bán riêng theo chi nhánh (Ưu tiên: P1)

**Mục tiêu**: Owner/Manager xem, đặt và bỏ khung giờ riêng cho món chung tại chi nhánh; menu khách và kiểm tra giỏ dùng khung giờ hiệu lực.
**Tiêu chí kiểm thử độc lập**: gọi API đặt/liệt kê/xóa khung giờ riêng và kiểm tra `effective_menu::for_branch` + `cart` theo khung giờ riêng.

- [X] T003 [US1] Tạo handler `app/be/src/http/handlers/branch_item_hours.rs` (index/update/destroy, kiểm `services::categories::clean_window`, upsert, audit `branch_item.hours`, DELETE chỉ ghi audit khi thực sự xóa) và khai báo trong `app/be/src/http/handlers/mod.rs`
- [X] T004 [US1] Đăng ký route `GET/PUT/DELETE /branches/{branch}/item-hours[/{item}]` trong `app/be/src/routes/web.rs` (nhóm MANAGEMENT + `require_branch` + `bump_menu_cache`)
- [X] T005 [P] [US1] Viết test `app/be/tests/branch_item_hours.rs` (đặt, liệt kê, trở về chung, 422/404/403, audit) và bổ sung test khung giờ riêng trong `app/be/tests/effective_menu.rs`

## Pha 4: User Story 2 - UI khung giờ bán riêng trên màn Menu tại chi nhánh (Ưu tiên: P1)

**Mục tiêu**: Trên `/admin/menu/branch` đặt/bỏ khung giờ riêng cho món, thấy khung giờ hiệu lực và nhãn khung giờ riêng.
**Tiêu chí kiểm thử độc lập**: test component `BranchMenuView` với API mock.

- [X] T006 [P] [US2] Thêm `ItemHours`, `fetchItemHours`, `setItemHours`, `resetItemHours`, `hourMap` vào `app/fe/src/lib/branchMenu.ts`
- [X] T007 [US2] Cập nhật `app/fe/src/views/admin/BranchMenuView.vue`: hiển thị khung giờ hiệu lực, nhãn khung giờ riêng, form nhập giờ (kiểm client theo luật `clean_window`), nút "Trở về khung giờ chung"
- [X] T008 [P] [US2] Bổ sung test trong `app/fe/src/__tests__/branch-menu.spec.ts` và `app/fe/src/__tests__/branch-menu-view.spec.ts`

## Pha cuối: Polish & Cross-cutting

- [X] T009 Cập nhật `docs/nghiep-vu.md` mục 4.7 với hợp đồng API khung giờ bán riêng chi nhánh
- [X] T010 Chạy `cargo fmt --check`, `cargo clippy --all-targets`, `cargo test` (BE) và lint/type-check/vitest (FE), lưu log tổng kết vào `.specify/specs/E-09/evidence/`
- [X] T011 Ghi `.specify/specs/E-09/evidence/test-cases.md` (và ảnh nếu chạy được giao diện)

## Sơ đồ phụ thuộc

- T001 → T002 → T003 → T004 → T005
- T006 → T007 → T008
- T005 và T008 độc lập nhau; T009 sau T004/T007; T010 sau T005/T008; T011 sau T010.

## Chiến lược triển khai

- MVP đề xuất: User Story 1 + User Story 2 cùng một PR vì hạng mục BE+FE 3 giờ.
- Thứ tự: BE (T001–T005) → FE (T006–T008) → tài liệu + kiểm tra + bằng chứng (T009–T011).

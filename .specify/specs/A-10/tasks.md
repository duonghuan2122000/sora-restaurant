# Danh sách Task: Màn danh sách nhân viên

**Mã PBI**: A-10
**Nguồn**: plan.md, spec.md

## Pha 1: Setup

- [X] T001 Xác nhận môi trường FE chạy được (`npm install`) tại `app/fe`

## Pha 2: Foundational

- [X] T002 Tạo lib `app/fe/src/lib/staff.ts` (kiểu, `ROLE_LABELS`, `buildStaffQuery`, `fetchStaff`, `fetchBranches`)
- [X] T003 [P] Thêm cờ `managementOnly` vào `app/fe/src/lib/admin-nav.ts` và lọc trong `app/fe/src/components/admin/AdminLayout.vue`
- [X] T004 [P] Hỗ trợ `meta.managementOnly` trong `app/fe/src/router/guard.ts`

## Pha 3: User Story 1 - Xem và lọc danh sách nhân viên (Ưu tiên: P1)

**Mục tiêu**: Owner/Manager xem, lọc, tìm, phân trang danh sách nhân viên.
**Tiêu chí kiểm thử độc lập**: mở `/admin/staff` với owner/manager, đổi bộ lọc thấy yêu cầu và danh sách đổi theo.

- [X] T005 [US1] Tạo view `app/fe/src/views/admin/StaffListView.vue`
- [X] T006 [US1] Thêm route `/admin/staff` trong `app/fe/src/router/admin.ts`
- [X] T007 [P] [US1] Test `app/fe/src/__tests__/staff.spec.ts`
- [X] T008 [P] [US1] Test `app/fe/src/__tests__/staff-view.spec.ts` (gồm guard/nav theo vai trò)

## Pha cuối: Polish & Cross-cutting

- [X] T009 Chạy `npm run build`, `npm run test:unit`, `npm run lint`; lưu bằng chứng vào `.specify/specs/A-10/evidence/`
- [X] T010 Cập nhật `app/fe/CLAUDE.md` và `docs/nghiep-vu.md`

## Sơ đồ phụ thuộc

T002–T004 → T005 → T006 → T007/T008 → T009 → T010.

## Chiến lược triển khai

- MVP: toàn bộ User Story 1. Song song: T003/T004; T007/T008.

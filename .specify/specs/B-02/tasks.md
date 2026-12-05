# Danh sách Task: Màn thông tin thương hiệu

**Mã PBI**: B-02
**Nguồn**: plan.md, spec.md

## Pha 1: Setup

- [X] T001 Xác nhận môi trường FE chạy được (`npm install` nếu thiếu) tại `app/fe`

## Pha 2: Foundational

- [X] T002 Tạo lib `app/fe/src/lib/brand.ts`: kiểu `Brand`, `fetchBrand`, `saveBrand`, `validateBrand`
- [X] T003 [P] Thêm cờ `ownerOnly` vào `app/fe/src/lib/admin-nav.ts` và mục "Thương hiệu"; lọc mục theo vai trò trong `app/fe/src/components/admin/AdminLayout.vue`
- [X] T004 [P] Hỗ trợ `meta.ownerOnly` trong `app/fe/src/router/guard.ts`

## Pha 3: User Story 1 - Owner xem và sửa thương hiệu (Ưu tiên: P1)

**Mục tiêu**: Owner xem, sửa tên/màu/logo/ảnh bìa và lưu.
**Tiêu chí kiểm thử độc lập**: mở `/admin/brand` với tài khoản owner, sửa và lưu thấy giá trị mới; lỗi hiện đúng ô.

- [X] T005 [US1] Tạo view `app/fe/src/views/admin/BrandView.vue` (form, xem trước, ImageUploader, trạng thái tải/lỗi/lưu)
- [X] T006 [US1] Thêm route `/admin/brand` (`meta.ownerOnly`) trong `app/fe/src/router/admin.ts`
- [X] T007 [P] [US1] Viết test `app/fe/src/__tests__/brand.spec.ts` (validate, fetch/save)
- [X] T008 [P] [US1] Viết test `app/fe/src/__tests__/brand-view.spec.ts` (tải, lưu, lỗi, khóa nút, màu, xóa ảnh) và test guard/nav cho vai trò

## Pha cuối: Polish & Cross-cutting

- [X] T009 Chạy `npm run build`, `npm run test:unit`, `npm run lint`; lưu kết quả/ảnh bằng chứng vào `.specify/specs/B-02/evidence/`
- [X] T010 Cập nhật `app/fe/CLAUDE.md` và `docs/nghiep-vu.md` (mục 4.6)

## Sơ đồ phụ thuộc

T002–T004 → T005 → T006 → T007/T008 → T009 → T010.

## Chiến lược triển khai

- MVP: toàn bộ User Story 1 (chỉ có một story).
- Song song: T003/T004; T007/T008.

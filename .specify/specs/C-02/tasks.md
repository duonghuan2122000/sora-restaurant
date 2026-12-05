# Danh sách Task: Màn danh mục

**Mã PBI**: C-02
**Nguồn**: plan.md, spec.md

## Pha 1: Setup

- [X] T001 Thêm route `menu/categories` (`meta: { ownerOnly: true }`, nạp `views/admin/CategoryListView.vue`) trong `app/fe/src/router/admin.ts` và mục "Danh mục" (`ownerOnly`) trong `app/fe/src/lib/admin-nav.ts`

## Pha 2: Foundational

- [X] T002 Tạo `app/fe/src/lib/categories.ts`: kiểu `Category`, `CategoryInput`, các hàm gọi API C-01, `validateCategory`, `buildCategoryPayload`, `formatTimeRange`
- [X] T003 [P] Viết test `app/fe/src/__tests__/categories.spec.ts` cho validate/payload/API

## Pha 3: User Story 1 - Xem và ẩn/hiện danh mục (P1)

**Tiêu chí kiểm thử độc lập**: mở màn thấy danh sách đúng, ẩn/hiện nhanh hoạt động, trạng thái tải/rỗng/lỗi.

- [X] T004 [US1] Tạo `app/fe/src/views/admin/CategoryListView.vue` (danh sách, nhãn ẩn, khung giờ, ẩn/hiện nhanh, SCSS BEM `sora-category-list`)
- [X] T005 [P] [US1] Viết test `app/fe/src/__tests__/category-view.spec.ts`: danh sách, rỗng, lỗi + thử lại, ẩn/hiện

## Pha 4: User Story 2 - Thêm/sửa danh mục (P1)

- [X] T006 [US2] Tạo `app/fe/src/components/admin/CategoryFormDialog.vue` (tên, giờ từ/đến, hiển thị; lỗi theo trường; chống bấm đôi)
- [X] T007 [US2] Nối hộp thoại vào `CategoryListView.vue` (Thêm/Sửa, làm mới danh sách)
- [X] T008 [P] [US2] Viết test `app/fe/src/__tests__/category-form.spec.ts`

## Pha 5: User Story 3 - Xóa danh mục (P2)

- [X] T009 [US3] Thêm xác nhận xóa vào `CategoryListView.vue`: 409 `category_not_empty` → thông báo riêng, 404 → làm mới, chống bấm đôi
- [X] T010 [P] [US3] Bổ sung test xóa vào `category-view.spec.ts`

## Pha cuối: Polish

- [X] T011 Thêm mục "Màn danh mục (C-02)" vào `app/fe/CLAUDE.md` và dòng ghi chú ở mục 4.1 `docs/nghiep-vu.md`
- [X] T012 Chạy `npm run build`, `npm run test:unit`, `npm run lint` trong `app/fe`; ghi log và `test-cases.md` vào `.specify/specs/C-02/evidence/`
- [X] T013 Ghi `.specify/specs/C-02/wiki-note.md` (≤ 25 dòng)

## Phụ thuộc

T001 → T002 → T004 → T007 → T009; T006 → T007; test song song sau code tương ứng; T011–T013 sau cùng.

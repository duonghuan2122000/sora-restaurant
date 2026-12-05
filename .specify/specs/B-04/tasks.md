# Danh sách Task: Màn danh sách + form chi nhánh

**Mã PBI**: B-04
**Nguồn**: plan.md, spec.md

## Pha 1: Setup

- [X] T001 Thêm cờ `managementOnly: true` cho mục "Chi nhánh" trong `app/fe/src/lib/admin-nav.ts` và route `branches` (`meta: { managementOnly: true }`, nạp `views/admin/BranchListView.vue`) trong `app/fe/src/router/admin.ts`

## Pha 2: Foundational

- [X] T002 Tạo `app/fe/src/lib/branches.ts`: kiểu `Branch`, `BranchInput`, `emptyBranchInput`, `branchToInput`, `fetchBranchList` (`GET /branches`), `createBranch` (`POST /branches`), `updateBranch` (`PUT /branches/{id}`), `buildBranchPayload` (chuỗi rỗng → `null`), `validateBranch` (mã 3–50 ký tự `a-z0-9-`, không đầu/cuối `-`; tên bắt buộc ≤100; địa chỉ ≤255; SĐT 8–15 chữ số, `+` đầu), `STATUS_LABELS`
- [X] T003 [P] Viết test đơn vị `app/fe/src/__tests__/branches.spec.ts` cho `validateBranch`, `buildBranchPayload` và các hàm gọi API (mô phỏng `web()`)

## Pha 3: User Story 1 - Xem danh sách chi nhánh (Ưu tiên: P1)

**Mục tiêu**: Owner/Manager xem danh sách; vai trò khác không vào được.
**Tiêu chí kiểm thử độc lập**: mở `/admin/branches` thấy đúng danh sách, trạng thái tải/rỗng/lỗi, Manager không có nút thêm/sửa.

- [X] T004 [US1] Tạo `app/fe/src/views/admin/BranchListView.vue`: tải danh sách, bảng ≥768 px / thẻ ở mobile (mã, tên, địa chỉ, SĐT, trạng thái), trạng thái đang tải/rỗng/lỗi có nút thử lại, SCSS BEM `sora-branch-list`
- [X] T005 [P] [US1] Viết test `app/fe/src/__tests__/branch-view.spec.ts`: hiển thị danh sách, rỗng, lỗi + thử lại, Owner thấy nút Thêm/Sửa còn Manager thì không

## Pha 4: User Story 2 - Thêm và sửa chi nhánh (Ưu tiên: P1)

**Mục tiêu**: Owner tạo/sửa chi nhánh, lỗi hiện đúng ô.
**Tiêu chí kiểm thử độc lập**: tạo và sửa thành công làm danh sách cập nhật; lỗi 422 hiện dưới đúng ô; không gửi đôi.

- [X] T006 [US2] Tạo `app/fe/src/components/admin/BranchFormDialog.vue` (mã, tên, địa chỉ, SĐT; `useFormErrors`, `FieldError`, kiểm tra cục bộ, chống bấm đôi, chú thích mã dùng trong đường dẫn, SCSS BEM `sora-branch-form`)
- [X] T007 [US2] Nối hộp thoại vào `app/fe/src/views/admin/BranchListView.vue`: nút "Thêm chi nhánh", "Sửa" (chỉ Owner), làm mới danh sách khi lưu, xử lý 404 bằng thông báo và tải lại
- [X] T008 [P] [US2] Viết test `app/fe/src/__tests__/branch-form.spec.ts`: kiểm tra cục bộ, lỗi 422 theo trường, giữ dữ liệu khi lỗi, chống bấm đôi, nạp sẵn dữ liệu khi sửa, để trống = `null`

## Pha cuối: Polish & Cross-cutting

- [X] T009 Thêm mục "Màn chi nhánh (B-04)" vào `app/fe/CLAUDE.md` và một dòng về màn `/admin/branches` ở mục 4.6 trong `docs/nghiep-vu.md`
- [X] T010 Chạy `npm run build`, `npm run test:unit`, `npm run lint` trong `app/fe`; ghi log vào `.specify/specs/B-04/evidence/` (log test + file test case `test-cases.md`; ảnh chụp kết quả nếu môi trường cho phép)
- [X] T011 Ghi `.specify/specs/B-04/wiki-note.md` (≤ 25 dòng, theo chế độ batch)

## Sơ đồ phụ thuộc

T001 → T002 → (US1: T004 → T007) và (US2: T006 → T007); test T003/T005/T008 song song sau phần code tương ứng; T009–T011 sau cùng.

## Chiến lược triển khai

- MVP: US1 (xem danh sách) rồi US2 (thêm/sửa).
- Song song: T003, T005, T008 (khác file).

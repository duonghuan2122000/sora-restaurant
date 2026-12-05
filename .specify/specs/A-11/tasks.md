# Danh sách Task: Form nhân viên, khóa và đặt lại mật khẩu

**Mã PBI**: A-11
**Nguồn**: plan.md, spec.md, research.md, quickstart.md

## Pha 1: Setup

- [X] T001 Đọc `app/fe/src/views/admin/StaffListView.vue`, `app/fe/src/lib/staff.ts`, `app/fe/src/components/FieldError.vue` để nắm quy ước hiện có (không đổi file)

## Pha 2: Foundational

- [X] T002 Mở rộng `app/fe/src/lib/staff.ts`: kiểu `StaffInput`, `STATIONS`/`STATION_LABELS`, `createStaff`, `updateStaff`, `setStaffActive`, `resetStaffPassword`, `validateStaff`, `buildStaffPayload`, `canManage`
- [X] T003 [P] Thêm test unit cho các hàm mới trong `app/fe/src/__tests__/staff.spec.ts`

## Pha 3: User Story 1 - Tạo và sửa nhân viên (Ưu tiên: P1)

**Mục tiêu**: Owner/Manager tạo, sửa nhân viên; lỗi theo trường hiện đúng ô.
**Tiêu chí kiểm thử độc lập**: Lỗi 422 hiện dưới đúng ô; Manager bị giới hạn vai trò/chi nhánh; ô Trạm theo vai trò Bếp.

- [X] T004 [US1] Tạo `app/fe/src/components/admin/StaffFormDialog.vue` (tạo/sửa, `useFormErrors`, chống bấm đúp, giới hạn theo vai trò người thao tác, SCSS BEM `sora-staff-form`)
- [X] T005 [US1] Nối nút "Thêm nhân viên" và thao tác "Sửa" vào `app/fe/src/views/admin/StaffListView.vue`, tải lại giữ bộ lọc sau khi lưu
- [X] T006 [P] [US1] Test form tại `app/fe/src/__tests__/staff-form.spec.ts` (lỗi 422 đúng ô, giữ dữ liệu, ô Trạm, Manager bị giới hạn, chống bấm đúp)

## Pha 4: User Story 2 - Khóa/mở khóa và đặt lại mật khẩu (Ưu tiên: P2)

**Mục tiêu**: Khóa/mở khóa có xác nhận; đặt lại mật khẩu có nhập lại.
**Tiêu chí kiểm thử độc lập**: Trạng thái dòng đổi tại chỗ; không có thao tác cho Owner/chính mình.

- [X] T007 [P] [US2] Tạo `app/fe/src/components/admin/StaffConfirmDialog.vue` và `app/fe/src/components/admin/StaffPasswordDialog.vue`
- [X] T008 [US2] Thêm thao tác Khóa/Mở khóa/Đặt lại mật khẩu (ẩn theo `canManage`) vào `app/fe/src/views/admin/StaffListView.vue`
- [X] T009 [P] [US2] Test thao tác tại `app/fe/src/__tests__/staff-actions.spec.ts`

## Pha cuối: Polish & Cross-cutting

- [X] T010 Chạy `npm run build`, `npm run test:unit`, `npm run lint` trong `app/fe`, ghi log vào `.specify/specs/A-11/evidence/`
- [X] T011 Chụp ảnh bằng chứng ở 390/820/1280 px vào `.specify/specs/A-11/evidence/` (Playwright, API giả nếu không có BE) và ghi file test case
- [X] T012 Cập nhật `app/fe/CLAUDE.md` (mục form nhân viên A-11)

## Sơ đồ phụ thuộc

T002 → T004 → T005; T002 → T007 → T008; US2 dùng view đã sửa ở US1 (T005 trước T008).

## Chiến lược triển khai

- MVP: US1 (tạo/sửa), sau đó US2.
- Song song: T003, T006, T009 (khác file test).

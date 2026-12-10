# Danh sách Task: Chọn chi nhánh làm việc

**Mã PBI**: A-06
**Nguồn**: plan.md, spec.md

## Pha 1: Setup

- [X] T001 Xác nhận môi trường FE chạy được (`npm run test:unit`) tại app/fe, không thêm phụ thuộc mới

## Pha 2: Foundational

- [X] T002 Mở rộng store tại app/fe/src/stores/auth.ts: `branchId` (sessionStorage `sora-work-branch`), `currentBranch`, `needsBranch` (owner không bị bắt buộc), `selectBranch(id)`, `clear()` xóa lựa chọn

## Pha 3: User Story 1 - Chọn chi nhánh sau đăng nhập (Ưu tiên: P1)

**Mục tiêu**: Người được giao nhiều chi nhánh phải chọn trước khi vào trang vận hành; một chi nhánh thì tự chọn.
**Tiêu chí kiểm thử độc lập**: Đăng nhập user 2 chi nhánh bị chuyển tới màn chọn, chọn xong quay lại trang định mở.

- [X] T003 [US1] Tạo route `/chon-chi-nhanh` tại app/fe/src/router/branch.ts và ghép vào app/fe/src/router/index.ts
- [X] T004 [US1] Mở rộng guard tại app/fe/src/router/guard.ts: chặn khi `needsBranch` (trừ `meta.branchOptional`), giữ `redirect`; màn chọn chuyển đi khi không cần chọn
- [X] T005 [US1] Tạo app/fe/src/views/BranchSelectView.vue: danh sách chi nhánh, trạng thái chưa được giao chi nhánh kèm nút đăng xuất, SCSS BEM `sora-`, 390/820/1280px

## Pha 4: User Story 2 - Đổi chi nhánh trên thanh trên (Ưu tiên: P1)

**Mục tiêu**: Hiện tên chi nhánh và đổi được không cần đăng nhập lại.
**Tiêu chí kiểm thử độc lập**: Thanh trên hiện tên; chọn chi nhánh khác thì store đổi.

- [X] T006 [P] [US2] Tạo app/fe/src/components/BranchSwitcher.vue (một chi nhánh: nhãn; nhiều: select)
- [X] T007 [US2] Gắn BranchSwitcher vào app/fe/src/components/admin/AdminLayout.vue và slot actions của app/fe/src/layouts/KdsLayout.vue (hoặc view KDS)

## Pha cuối: Polish & Cross-cutting

- [X] T008 Viết app/fe/src/__tests__/branch.spec.ts (store, guard, view, switcher) và chạy `npm run test:unit`, `npm run lint`, `npm run build`
- [X] T009 Chụp ảnh màn chọn chi nhánh ở 390/820/1280 px, ghi test-cases.md và test-output.txt (đã dọn) vào .specify/specs/A-06/evidence/
- [X] T010 Cập nhật app/fe/CLAUDE.md (mục A-06) và docs nếu cần

## Sơ đồ phụ thuộc

T002 → T003, T004, T005, T006 → T007 → T008 → T009 → T010.

## Chiến lược triển khai

- MVP: US1 (T002–T005); sau đó US2 (T006–T007).
- Song song: T006 độc lập với T003–T005 sau khi có T002.

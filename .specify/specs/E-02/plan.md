# Plan: E-02 (chế độ gọn, chỉ FE)

- Thêm `app/fe/src/lib/branchMenu.ts`, `views/admin/BranchMenuView.vue`, `__tests__/branch-menu-view.spec.ts`.
- Sửa `router/admin.ts` (route `menu/branch`, `managementOnly`) và `lib/admin-nav.ts` (mục "Menu chi nhánh").
- Lấy danh sách món bằng `fetchMenuItems()` của C-06, lọc danh mục phía client; ghi đè từ `GET item-overrides` của E-01.
- Không cập nhật lạc quan: gọi API xong mới đổi công tắc; một yêu cầu tại một thời điểm.

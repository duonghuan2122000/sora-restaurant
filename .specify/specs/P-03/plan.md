# Kế hoạch P-03 (chế độ gọn)
- `views/admin/OwnItemsView.vue` (mới), route `menu/own-items` + mục nav (`managementOnly`).
- `lib/ownItems.ts`: `OwnItem extends MenuItem`, thêm `saveOwnItem`, `submitOwnItem`.
- `MenuItemFormDialog.vue`: thêm prop `ownBranchId` (dùng lại form C-07; bỏ chọn chi nhánh, xác nhận BR-13, nhóm tùy chọn).
- BE: chuyển `GET /menu/categories` sang nhóm Owner + Manager (thiếu thì Manager không chọn được danh mục). Ghi vẫn chỉ Owner.
- Rủi ro: quyền (BE vẫn chốt); đổi chi nhánh khi đang mở hộp thoại phải đóng hộp thoại.

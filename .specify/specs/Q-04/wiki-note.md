# Wiki note — Q-04

**Đã làm**: FE bước xác nhận BR-13 trong hộp thoại sửa món (MenuItemFormDialog.vue). Đổi giá + có chi nhánh giữ giá riêng → liệt kê, mặc định giữ, tích ô để đè.
**File**: app/fe/src/lib/menuItems.ts, app/fe/src/components/admin/MenuItemFormDialog.vue, app/fe/src/__tests__/menu-item-form.spec.ts.
**Quyết định**: PUT /menu/items/{id} gửi giá cũ; giá mới qua PUT base-price.
**Wiki**: trang giá chung/giá chi nhánh, lộ trình làn Q.

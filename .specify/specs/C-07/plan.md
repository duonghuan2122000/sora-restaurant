# Kế hoạch: C-07 Form món

- `app/fe/src/lib/menuItems.ts`: thêm kiểu `MenuItemInput`, nhãn, `validateMenuItem`, `buildMenuItemPayload`, `createMenuItem`, `updateMenuItem`.
- `app/fe/src/components/admin/MenuItemFormDialog.vue`: hộp thoại theo mẫu `CategoryFormDialog` (`useFormErrors`, BEM `sora-item-form`).
- `app/fe/src/views/admin/MenuItemListView.vue`: nút "Thêm món", nút "Sửa" mỗi dòng, tải lại sau khi lưu.
- Test: `app/fe/src/__tests__/menu-item-form.spec.ts`.
- Quyết định: kiểm tra client chỉ để phản hồi nhanh, BE là chốt chặn (làm tròn giá, trùng tên). Không đổi BE.

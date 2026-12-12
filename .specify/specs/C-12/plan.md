# Kế hoạch: C-12
- `app/fe/src/lib/optionGroups.ts`: thêm `fetchItemGroups`, `attachGroup`, `detachGroup`, `reorderItemGroups`.
- `app/fe/src/components/admin/ItemOptionGroupsSection.vue`: phần gắn nhóm (tự gọi API ngay, vì BE C-11 thao tác theo món đã tồn tại).
- `MenuItemFormDialog.vue`: chèn phần này khi `item` có; món mới hiện gợi ý.
- Quyết định: gắn/bỏ/sắp xếp có hiệu lực ngay, không đi qua nút "Lưu" của form (không đổi BE).
- Test: `app/fe/src/__tests__/item-option-groups.spec.ts`.

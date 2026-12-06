# Kế hoạch C-10 (FE)
- `app/fe/src/lib/optionGroups.ts`: kiểu, validate (nhóm/lựa chọn), API wrapper, `describeSelect`.
- `app/fe/src/views/admin/OptionGroupListView.vue`: danh sách nhóm + lựa chọn, xác nhận xóa.
- `app/fe/src/components/admin/OptionFormDialog.vue`: form nhóm hoặc lựa chọn theo prop `mode`.
- Router `admin.ts` thêm `menu/option-groups` (`ownerOnly`); `admin-nav.ts` thêm mục "Tùy chọn".
- Quyết định: nút lên/xuống thay kéo thả; sau mỗi thao tác ghi tải lại danh sách để khớp máy chủ.
- Test: `src/__tests__/option-groups.spec.ts`.
- CSS SCSS, BEM `sora-`; mobile-first.

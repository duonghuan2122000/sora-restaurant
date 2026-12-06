# wiki-note C-10
- Đã làm: màn `/admin/menu/option-groups` (Owner) quản lý nhóm tùy chọn + lựa chọn qua API C-09.
- File chính: `app/fe/src/lib/optionGroups.ts`, `views/admin/OptionGroupListView.vue`, `components/admin/OptionFormDialog.vue`, route trong `router/admin.ts`, mục "Tùy chọn" trong `lib/admin-nav.ts`, test `__tests__/option-groups.spec.ts`.
- Quyết định: nút lên/xuống gọi `reorder` (kéo thả để sau); mọi thao tác ghi tải lại danh sách; hết hàng là cờ chung (E-07 làm theo chi nhánh).
- Wiki nên cập nhật: trang FE/menu admin (công nghệ), lộ trình (C-10 xong).

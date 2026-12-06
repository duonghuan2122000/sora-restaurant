# Ghi chú wiki: E-02 Menu tại chi nhánh

- Đã làm: màn `/admin/menu/branch` (owner/manager) với công tắc bật/tắt bán từng món tại chi nhánh hiện tại.
- File chính: `app/fe/src/lib/branchMenu.ts`, `app/fe/src/views/admin/BranchMenuView.vue`, `app/fe/src/router/admin.ts`, `app/fe/src/lib/admin-nav.ts`.
- Quyết định: món chưa có ghi đè = đang bán; không cập nhật lạc quan; lọc danh mục phía client.
- Chưa làm: ghi đè giá/hết món/khung giờ (hạng mục khác).
- Wiki nên cập nhật: trang FE màn quản trị, lộ trình E-02.

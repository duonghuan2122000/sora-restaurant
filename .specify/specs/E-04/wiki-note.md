# Ghi chú wiki: E-04
- Đã làm: UI giá riêng trên `/admin/menu/branch`: nhãn "Giá riêng", đặt giá, "Trở về giá chung".
- File chính: `app/fe/src/lib/branchMenu.ts`, `app/fe/src/views/admin/BranchMenuView.vue`, test `branch-menu-view.spec.ts`.
- Quyết định: không cập nhật lạc quan; giá hiển thị lấy từ BE (đã làm tròn); FE chỉ kiểm tra số nguyên không âm.
- Wiki nên cập nhật: FE màn quản trị, làn overrides (E), lộ trình E-04.

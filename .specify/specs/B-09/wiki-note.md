# wiki-note B-09
- Làm: nút Tạm đóng/Mở lại (Owner) ở danh sách chi nhánh; ScanView hiện trang "Quán đang tạm nghỉ" khi `branch_unavailable`.
- File: app/fe/src/lib/branches.ts, views/admin/BranchListView.vue, views/customer/ScanView.vue.
- Quyết định: nhãn `paused` = "Tạm đóng" (sửa lỗi nhãn cũ `closed`); xác nhận bằng window.confirm; lỗi 409 hiện thông báo BE.
- Wiki nên cập nhật: cong-nghe FE (màn chi nhánh), lo-trinh B-09.

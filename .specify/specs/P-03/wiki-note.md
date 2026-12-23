# P-03 — ghi chú cho wiki
- Đã làm: màn `/admin/menu/own-items` (Owner, Manager): danh sách món riêng, trạng thái, lý do từ chối, tạo/sửa Nháp và Từ chối, gửi duyệt.
- File: app/fe/src/views/admin/OwnItemsView.vue, lib/ownItems.ts, components/admin/MenuItemFormDialog.vue (prop `ownBranchId`).
- Quy tắc mới: `GET /menu/categories` mở cho Manager (chỉ đọc); ghi danh mục vẫn chỉ Owner.
- Tồn đọng: `GET /menu/items` vẫn chỉ Owner nên màn Menu chi nhánh (E-02) có thể lỗi 403 với Manager; cần kiểm.
- Trang nên cập nhật: nghiệp vụ món riêng/duyệt, phân quyền API, lộ trình.

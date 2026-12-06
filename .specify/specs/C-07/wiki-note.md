# Wiki note C-07

- Đã làm: form thêm/sửa món (hộp thoại) trên `/admin/menu/items`: tên, danh mục, giá, giá gốc, mô tả, nhãn, trạm, trạng thái, khung giờ.
- File chính: `app/fe/src/lib/menuItems.ts`, `app/fe/src/components/admin/MenuItemFormDialog.vue`, `app/fe/src/views/admin/MenuItemListView.vue`.
- Quy tắc: kiểm tra client theo bảng 4.2, BE làm tròn giá và kiểm trùng tên; lỗi 422 hiện dưới ô. Không route riêng.
- Wiki nên cập nhật: trang FE màn danh sách/form món; lộ trình đánh dấu C-07 xong.

# Wiki note — Q-06
**Đã làm**: màn FE `/admin/menu/bulk-price` (Owner) dùng API Q-05: xem trước rồi áp dụng.
**File chính**: `app/fe/src/lib/bulkPrice.ts`, `app/fe/src/views/admin/BulkPriceView.vue`, route trong `router/admin.ts`, nav "Sửa giá hàng loạt", test `__tests__/bulk-price-view.spec.ts`.
**Quy tắc**: Áp dụng chỉ bật khi có xem trước còn hiệu lực; sửa ô xóa xem trước; bảng hiện số chi nhánh giữ giá riêng (BR-13) và món bỏ qua kèm lý do.
**Wiki nên cập nhật**: trang giá chung/chi nhánh, màn quản trị menu, lộ trình làn Q.

# Plan Q-06 (chế độ gọn, chỉ FE)
- `app/fe/src/lib/bulkPrice.ts`: kiểu, `validateBulk`, `buildBulkPayload`, `submitBulkPrice` (POST /menu/items/bulk-price qua `web()`).
- `app/fe/src/views/admin/BulkPriceView.vue`: form + bảng xem trước + danh sách bỏ qua.
- Route `menu/bulk-price` (`ownerOnly`) trong `router/admin.ts`; mục nav "Sửa giá hàng loạt" (`ownerOnly`).
- Danh mục/món lấy từ `fetchCategories`, `fetchMenuItems` có sẵn.
- Rủi ro: giá có thể đổi giữa xem trước và áp dụng; máy chủ tính lại khi áp dụng nên an toàn.

# Ghi chú wiki: F-12

- Đã làm: màn giỏ hàng khách `/m/cart` (route `customer-cart`), `setNote` trong store giỏ.
- File chính: `app/fe/src/views/customer/CartView.vue`, `app/fe/src/stores/cart.ts`, `app/fe/src/router/customer.ts`, `app/fe/src/__tests__/cart-view.spec.ts`.
- Quy tắc: sửa SL (về 0 xóa), xóa dòng, sửa ghi chú ≤ 200 (đổi khóa, gộp nếu trùng), tổng tiền; giỏ trống có nút về menu.
- Tạm: tên/giá từ `fakeCustomerMenu`, chưa có biến thể/topping; nút "Gửi đơn" chưa điều hướng (H-04).
- Trang wiki nên cập nhật: FE khách / giỏ hàng, lộ trình F-12.

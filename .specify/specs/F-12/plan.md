# Kế hoạch: F-12

- Thêm `setNote(key, note)` vào `app/fe/src/stores/cart.ts` (đổi khóa, gộp nếu trùng).
- Thêm `app/fe/src/views/customer/CartView.vue` (SCSS BEM `sora-cart`), dùng `lineTotal` (F-10), `formatVnd`, `CustomerFooter`.
- Thêm route `cart` vào `app/fe/src/router/customer.ts`.
- Test: `app/fe/src/__tests__/cart-view.spec.ts`.
- Rủi ro: giá chỉ hiển thị, server tính lại khi gửi đơn; ghi chú ≤ 200.

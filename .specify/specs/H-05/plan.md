# Kế hoạch H-05
- `lib/orders.ts`: `submitOrder` gửi `seen_price` theo dòng; `parseLineIssues` đọc lỗi 422.
- `views/customer/ConfirmView.vue`: trạng thái `issues`, `seen`; nút Bỏ món / Đồng ý giá mới.
- Test: `__tests__/confirm-view.spec.ts`.

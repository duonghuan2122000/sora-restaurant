# Wiki note H-07 — Trang "Đơn của bàn"
- Đã làm: route `/m/orders` (`customer-orders`) hiện các lượt gọi của phiên, trạng thái từng món (Chờ xác nhận/Đang làm/Sẵn sàng/Đã phục vụ/Đã hủy), món hủy gạch ngang kèm lý do, tổng tham khảo lấy từ `total` của BE (không tính món hủy).
- File chính: `app/fe/src/views/customer/OrdersView.vue`, `app/fe/src/lib/orders.ts` (`fetchSessionOrders`, `itemStatusLabel`), `app/fe/src/router/customer.ts`, test `app/fe/src/__tests__/orders-view.spec.ts`.
- Quyết định: BE H-06 đã có nên bám hợp đồng thật; chế độ gọn (không tách plan/tasks); chưa có nút điều hướng tới trang (làm cùng H-08/footer), chưa realtime (RT-06).
- Kiểm tra: eslint, vue-tsc sạch; vitest 401 test qua. Không chụp ảnh bằng chứng (chạy agent-browser ngoài phạm vi chế độ gọn).
- Wiki nên cập nhật: lo-trinh (H-07 xong), prototype/khách theo dõi đơn.

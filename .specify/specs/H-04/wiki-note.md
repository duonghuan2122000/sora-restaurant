# H-04 — ghi chú wiki
- Đã làm: màn `/m/confirm` gửi đơn tới POST orders (H-03), chống bấm 2 lần, xóa giỏ khi thành công.
- Code chính: app/fe/src/views/customer/ConfirmView.vue, lib/orders.ts, router/customer.ts.
- Quy tắc: `idempotency_key` giữ nguyên khi thử lại cùng nội dung giỏ, đổi giỏ thì sinh khóa mới (BR-03).
- Chưa làm: lỗi theo dòng (H-05), hỏi lại BR-17, ghi chú đơn, thông báo thành công/màn theo dõi đơn.
- Wiki nên cập nhật: lộ trình H-04, FE khách.

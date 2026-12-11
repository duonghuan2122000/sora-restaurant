# H-05 — ghi chú wiki
- Đã làm: ConfirmView xử lý 422 theo dòng: hết món/không bán/ngoài giờ (bỏ món), đổi giá (đồng ý giá mới rồi gửi lại).
- Code: app/fe/src/lib/orders.ts (parseLineIssues, seen_price), views/customer/ConfirmView.vue.
- Quy tắc: giá khách đã đồng ý lưu theo khóa dòng, gửi làm `seen_price`; giá hiển thị là giá menu giả (shortcut) tới khi có API menu thật.
- Wiki nên cập nhật: lộ trình H-05, FE khách.

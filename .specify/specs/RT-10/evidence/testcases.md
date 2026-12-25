# Bằng chứng test — RT-10 Nhắc lượt gọi chờ quá 3 phút

Toàn bộ kiểm thử là unit test Vitest (component Vue, không có giao diện mới cần chụp ảnh — chỉ đổi màu nền/viền của mục đã có trong `ServiceRequestsView.vue`), nên không chụp ảnh `agent-browser`; bằng chứng là log test dưới đây.

## T001 — `isRequestOverdue` (app/fe/src/lib/serviceRequests.ts)
Kiểm thử gián tiếp qua các ca của `ServiceRequestsView` (không viết file test riêng cho hàm thuần vì logic đơn giản, đã phủ đủ qua component).

## T002 + T003 — Tô đỏ + nhắc âm thanh (app/fe/src/views/admin/ServiceRequestsView.vue)
File test: `app/fe/src/__tests__/service-requests.spec.ts`, describe `RT-10: nhắc lượt gọi chờ quá 3 phút`.

| Ca | Input | Kỳ vọng | Kết quả |
|----|-------|---------|---------|
| Tô đỏ theo ngưỡng | 1 yêu cầu `pending` tạo cách đây 1 phút, 1 yêu cầu tạo cách đây 10 phút | yêu cầu 10 phút có `data-overdue=true`, yêu cầu 1 phút `false` | PASS |
| Đã xử lý không tô đỏ | yêu cầu `acknowledged` tạo cách đây 10 phút | `data-overdue=false` | PASS |
| Không kêu lần tải đầu | mount với 1 yêu cầu đã quá hạn sẵn | `beepStart` không được gọi | PASS |
| Kêu khi phát sinh overdue mới | yêu cầu chưa quá hạn lúc mount, bật âm thanh, sau đó đồng hồ hệ thống tiến quá ngưỡng + thăm dò 10s | `data-overdue=true`, `beepStart` được gọi đúng 1 lần | PASS |
| Hết đỏ sau khi tiếp nhận | yêu cầu đang quá hạn, bấm "Tiếp nhận", BE trả về `acknowledged` | `data-overdue=false` sau khi tải lại | PASS |

## T005 — Kiểm tra toàn bộ (app/fe)

Lệnh đã chạy và kết quả:

```
npm run build        → ✓ built in 1.75s (gồm type-check, không lỗi)
npm run test:unit     → Test Files 88 passed (88); Tests 545 passed (545)
npm run lint           → lint:oxlint, lint:eslint đều qua, không lỗi
```

Không có task nào FAIL.

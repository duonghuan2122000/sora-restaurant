# Plan RT-10 — Nhắc lượt gọi chờ quá 3 phút

- Hằng số `OVERDUE_MINUTES = 3` + hàm `isRequestOverdue(it, now)` trong `app/fe/src/lib/serviceRequests.ts` (so `pending` + `now - created_at >= 3 phút`, tương tự cách K-05 tính `waitMinutes`).
- `ServiceRequestsView.vue`:
  - `now` là `ref(Date.now())`, cập nhật bằng `setInterval` riêng mỗi giây (chỉ để tick lại class tô đỏ, không gọi API) — dọn ở `onBeforeUnmount`.
  - Thêm class `sora-requests__item--overdue` khi `isRequestOverdue(it, now)` (dùng pattern class `--alert` như K-05, nhưng tên `--overdue` cho đúng ngữ cảnh "quá hạn chờ").
  - Sau mỗi `load(silent)`: so sánh tập id đang overdue trước/sau lần tải, nếu có id mới vượt ngưỡng (không có ở lần trước) → gọi `beep()` của `useAlertSound` một lần cho cả đợt (không theo số lượng). Lần tải đầu tiên (`loaded === false`) không kêu, chỉ tô đỏ ngay.
- Không đổi hợp đồng API, không đổi BE.
- Rủi ro: tính theo đồng hồ client (`new Date()`), lệch giờ máy khách/chủ không xử lý (chấp nhận theo giả định trong spec). Interval mỗi giây chỉ cập nhật 1 ref số, không gây tải đáng kể cho danh sách nhỏ.
- Test: `app/fe/src/__tests__/service-requests.spec.ts` — thêm ca test tô đỏ khi quá 3 phút, không tô khi chưa, không tô khi đã acknowledged, và chỉ beep khi có overdue mới (không beep ở lần tải đầu).

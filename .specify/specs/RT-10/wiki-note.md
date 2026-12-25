# Wiki note — RT-10 Nhắc lượt gọi chờ quá 3 phút

- Đã làm: màn `/admin/service-requests` (`ServiceRequestsView.vue`) tô đỏ (viền/nền đỏ, class `sora-requests__item--overdue`) cho yêu cầu đang "Chờ xử lý" quá 3 phút kể từ `created_at`, và phát lại âm thanh nhắc (tái dùng `useAlertSound().beep()` của RT-09) đúng 1 lần mỗi khi có yêu cầu mới vượt ngưỡng — không kêu ở lần kiểm tra đầu tiên dù lúc đó đã có sẵn yêu cầu quá hạn.
- File code chính:
  - `app/fe/src/lib/serviceRequests.ts`: thêm `OVERDUE_MINUTES = 3` và `isRequestOverdue(item, nowMs)`.
  - `app/fe/src/views/admin/ServiceRequestsView.vue`: `ref now` cập nhật mỗi giây bằng `setInterval` riêng (`clock`), hàm `checkOverdueBeep()` so tập id quá hạn hiện tại với lần kiểm tra trước (`seenOverdue`) để quyết định có `beep()` hay không; gọi ở cả tick đồng hồ lẫn sau mỗi `load()`.
- Quyết định/quy tắc mới:
  - Ngưỡng 3 phút cố định, áp dụng cho mọi loại yêu cầu (khác K-05 — ngưỡng món bếp đọc từ cấu hình chi nhánh).
  - Không beep dựa trên so sánh trước/sau `fetch` trong `load()` (sai vì `now` đã tick độc lập trước đó khiến overdue "đã cũ" trước khi fetch chạy) — phải dùng snapshot `seenOverdue` riêng, cập nhật ở mọi điểm kiểm tra (tick đồng hồ + sau load), null ban đầu để bỏ qua lần đầu.
- Trang wiki nên cập nhật: trang mô tả màn Xử lý yêu cầu/dịch vụ của nhân viên (G-03) — bổ sung mục cảnh báo quá hạn 3 phút; có thể liên kết tới trang K-05 (cảnh báo món bếp) như một pattern tương tự ở FE.

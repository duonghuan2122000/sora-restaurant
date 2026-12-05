# Nghiên cứu: N-04 — Spike Echo trên Vue nhận sự kiện

## Quyết định 1: Dùng lại `createEcho()` có sẵn, không viết lại cơ chế kết nối

- **Quyết định**: Trang spike gọi `createEcho()` từ `src/lib/echo.ts` (đã tồn tại từ trước, laravel-echo + pusher-js, broadcaster `reverb`), không viết lại logic kết nối riêng.
- **Lý do**: `echo.ts` đã đọc đúng các biến `VITE_REVERB_*` và đặt `authEndpoint` cho kênh private (dùng ở N-05). Dùng lại giữ một nguồn cấu hình duy nhất, tránh lệch cấu hình giữa các spike.
- **Phương án khác đã xem xét**: Tự new `Echo(...)` trực tiếp trong view — bị loại vì trùng lặp cấu hình, khó bảo trì khi N-05 đổi `authEndpoint`.

## Quyết định 2: Đăng ký kênh công khai `spike.reverb` đã có từ N-03

- **Quyết định**: Trang spike `echo.channel('spike.reverb').listen('.BroadcastSpikeQueued', ...).listen('.BroadcastSpikeImmediate', ...)` (kênh public, không cần `broadcasting/auth`).
- **Lý do**: Backend N-03 đã phát hai event này lên kênh `spike.reverb` qua `POST /api/realtime/spike/queued` và `/immediate` (xem `app/be/src/events.rs`, `app/be/src/routes/api/realtime.rs`). Dùng lại tránh phải sửa backend hoặc tạo kênh/sự kiện mới ngoài phạm vi N-04 (FE only).
- **Tên event broadcast**: laravel-rust theo cơ chế Pusher-protocol broadcast tên event là tên kiểu Rust (không có namespace App\\Events như Laravel PHP) — xác nhận bằng kiểm thử thủ công ở bước implement (evidence) và ghi lại tên chính xác đã quan sát được trong quickstart.md.
- **Phương án khác đã xem xét**: Tạo kênh/sự kiện thử riêng cho N-04 — bị loại vì N-03 đã có sẵn kịch bản phát sự kiện ổn định, dùng lại giảm rủi ro và đúng tinh thần "mỗi hạng mục dưới 4 giờ".

## Quyết định 3: Route riêng `/spike/echo`, theo đúng pattern `AuthSpikeView` đã có

- **Quyết định**: Thêm route `{ path: '/spike/echo', name: 'echo-spike', component: () => import('../views/EchoSpikeView.vue') }` vào `src/router/index.ts`, cùng cấu trúc với `/spike/auth` (`AuthSpikeView.vue`) đã có từ trước.
- **Lý do**: Giữ quy ước đặt tên nhất quán cho các trang spike tạm, dễ nhận biết và dễ gỡ sau khi không cần.
- **Phương án khác đã xem xét**: Nhúng logic Echo vào `HomeView` — bị loại vì lẫn vào luồng nghiệp vụ, đúng như "Ngoài phạm vi" trong spec.

## Quyết định 4: Quản lý trạng thái kết nối và danh sách sự kiện bằng `ref`/`reactive` cục bộ trong view

- **Quyết định**: Dùng `ref` cho trạng thái kết nối (`connecting | connected | error`) và một mảng (`ref<Array<...>>`) lưu các sự kiện nhận được gần nhất (giới hạn số lượng hiển thị, ví dụ 20 bản ghi mới nhất ở đầu danh sách), cập nhật trong `onMounted`, dọn dẹp (`leaveChannel`, `disconnect`) trong `onUnmounted`.
- **Lý do**: Đây là spike tạm, phạm vi nhỏ, không cần Pinia store riêng; đáp ứng FR-002/FR-003/FR-004 và trường hợp biên "nhiều sự kiện liên tiếp"/"unmount phải ngắt kết nối".
- **Phương án khác đã xem xét**: Tạo Pinia store riêng cho spike — bị loại vì over-engineering cho một trang sẽ gỡ bỏ, không phải thành phần nghiệp vụ lâu dài.

## Kết luận

Không còn điểm `NEEDS CLARIFICATION`. Toàn bộ quyết định dựa trên hạ tầng đã có từ N-03 (backend, kênh, sự kiện) và N-01 (pattern trang spike + router), N-04 chỉ thêm view + route FE và tài liệu cấu hình client.

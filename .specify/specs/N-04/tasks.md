# Danh sách Task: Spike Echo trên Vue nhận sự kiện

**Mã PBI**: N-04
**Nguồn**: plan.md, spec.md, research.md, quickstart.md

## Pha 1: Setup

- [X] T001 Xác nhận `app/fe/.env` tồn tại (copy từ `app/fe/.env.example` nếu chưa có) và dựng lại môi trường backend N-03 đang chạy được (MySQL, `app/be/.env` có `REVERB_APP_KEY`/`REVERB_APP_SECRET`) theo `.specify/specs/N-03/quickstart.md`, để có môi trường kiểm chứng cho các task sau.

## Pha 2: Foundational

- [X] T002 Thêm route `/spike/echo` (name: `echo-spike`, lazy import `EchoSpikeView.vue`) vào `app/fe/src/router/index.ts`, theo đúng mẫu route `/spike/auth` đã có.

## Pha 3: User Story 1 — Xem sự kiện realtime trên trang spike Echo (Ưu tiên: P1)

**Mục tiêu**: Lập trình viên mở `/spike/echo`, trang tự kết nối Reverb qua `createEcho()`, đăng ký kênh `spike.reverb`, hiển thị trạng thái kết nối và danh sách sự kiện nhận được; dọn kết nối khi rời trang.
**Tiêu chí kiểm thử độc lập**: Theo `quickstart.md` của N-04 — mở trang, gọi `curl .../spike/queued` hoặc `.../spike/immediate`, thấy sự kiện xuất hiện trong dưới 2 giây; tắt Reverb thấy trạng thái lỗi; rời trang không để lại kết nối WebSocket treo.

- [X] T003 [US1] Tạo `app/fe/src/views/EchoSpikeView.vue`: trong `onMounted`, gọi `createEcho()` từ `../lib/echo.ts`, lưu instance vào biến cục bộ, đăng ký lắng nghe sự kiện kết nối (`connecting`/`connected`/`error` qua `echo.connector.pusher.connection.bind(...)`) để cập nhật `ref<'connecting' | 'connected' | 'error'>` trạng thái hiển thị (FR-003, trường hợp biên thiếu/sai biến môi trường).
- [X] T004 [US1] Trong cùng `EchoSpikeView.vue`, đăng ký `echo.channel('spike.reverb').listen(...)` cho hai sự kiện `BroadcastSpikeQueued` và `BroadcastSpikeImmediate`; mỗi lần nhận, thêm bản ghi `{ event, message, receivedAt }` vào đầu một `ref` mảng, giữ tối đa 20 bản ghi gần nhất (FR-002, trường hợp biên "nhiều sự kiện liên tiếp"). Xác định đúng tên event cần truyền cho `.listen()` bằng kiểm chứng thủ công ở T006 trước khi chốt, cập nhật code nếu khác giả định.
- [X] T005 [US1] Trong `EchoSpikeView.vue`, thêm `onUnmounted` gọi `echo.leaveChannel('spike.reverb')` và `echo.disconnect()` để không để lại kết nối thừa (FR-004, trường hợp biên "rời trang"). Viết template hiển thị trạng thái kết nối (`.sora-echo-spike__status`) và danh sách sự kiện (`.sora-echo-spike__event-list`, mỗi dòng `.sora-echo-spike__event-item`) theo quy ước class `sora-` + BEM, dùng SCSS nested trong `<style scoped lang="scss">`.
- [X] T006 [US1] Kiểm chứng thủ công theo `.specify/specs/N-04/quickstart.md`: chạy đủ backend N-03 + `npm run dev`, mở `/spike/echo`, phát sự kiện `queued` và `immediate`, xác nhận hiển thị dưới 2 giây; tắt Reverb trước khi mở trang để xác nhận trạng thái lỗi hiển thị rõ; mở/rời trang nhiều lần kiểm tra không tăng số kết nối `ws` (DevTools Network). Ghi log/ảnh chụp và tên event thực tế quan sát được vào `.specify/specs/N-04/evidence/testcase.md` (tạo thư mục `evidence/` nếu chưa có).

## Pha cuối: Polish & Cross-cutting

- [X] T007 Chạy `cd app/fe && npm run build`, `npm run test:unit`, `npm run lint`; sửa lỗi phát sinh (nếu có) trước khi báo xong.
- [X] T008 Cập nhật `docs/yeu-cau-phi-chuc-nang.md` mục 7: ghi kết luận spike N-04 (cấu hình client `VITE_REVERB_*`, route `/spike/echo`, tên event Echo thực tế quan sát được, kết quả đạt/không đạt theo SC-001..SC-004).
- [X] T009 Cập nhật `docs/lo-trinh.md`: đổi `🚧 N-04` thành `✅ N-04` và tick checklist mục 10 tương ứng (thực hiện ở bước 6 của `/sora-new-feature`, không lặp lại ở đây nếu đã làm).

## Sơ đồ phụ thuộc

- T001 → T002 → T003 → T004 → T005 → T006 → T007 → T008.
- T002 chỉ phụ thuộc T001 (môi trường backend sẵn sàng, không bắt buộc backend phải chạy để sửa router, nhưng cần chạy để kiểm chứng ở T006).
- T003, T004, T005 đều sửa cùng file `EchoSpikeView.vue` nên làm tuần tự (không đánh `[P]`).
- Pha User Story 1 là lát cắt duy nhất của spike này; không có US2/US3.

## Chiến lược triển khai

- MVP đề xuất: toàn bộ US1 (T001–T006) — đây đã là toàn bộ phạm vi spike, không có phần cắt giảm thêm.
- Thứ tự giao hàng: hoàn thành US1 kèm kiểm chứng thủ công (T006) trước khi polish (T007–T009), đúng tinh thần spike 2 giờ.
- Không có cơ hội chạy song song đáng kể (mọi task sửa chung 1–2 file nhỏ của một trang spike tạm).

# Tasks RT-10 — Nhắc lượt gọi chờ quá 3 phút

- [X] T001 Thêm `OVERDUE_MINUTES` và `isRequestOverdue(item, nowMs)` vào `app/fe/src/lib/serviceRequests.ts` (so trạng thái `pending` + chênh lệch `created_at` so với `nowMs` ≥ 3 phút).
- [X] T002 Trong `app/fe/src/views/admin/ServiceRequestsView.vue`: thêm `ref` thời gian hiện tại cập nhật mỗi giây (dọn ở `onBeforeUnmount`), gắn class `sora-requests__item--overdue` theo `isRequestOverdue`, thêm style `--overdue` (tô đỏ) trong `<style scoped>`.
- [X] T003 Trong `load(silent)` của `ServiceRequestsView.vue`: sau khi có danh sách mới, so tập id đang overdue trước/sau; nếu phát sinh id overdue mới (và không phải lần tải đầu tiên) thì gọi `useAlertSound().beep()` một lần cho cả đợt.
- [X] T004 [P] Viết test trong `app/fe/src/__tests__/service-requests.spec.ts`: tô đỏ khi `pending` quá 3 phút; không tô khi < 3 phút; không tô khi `acknowledged`/`resolved`; tiếp nhận xong thì hết tô đỏ; beep đúng 1 lần khi phát sinh overdue mới, không beep ở lần tải đầu.
- [X] T005 Chạy `npm run build`, `npm run test:unit`, `npm run lint` trong `app/fe`; lưu kết quả tóm tắt vào `.specify/specs/RT-10/evidence/test-summary.md` (gồm số test qua/fail, lệnh đã chạy) làm bằng chứng.

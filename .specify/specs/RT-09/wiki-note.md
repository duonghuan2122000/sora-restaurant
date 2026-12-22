# wiki-note RT-09
- Đã làm: beep WebAudio khi có lượt gọi mới (`/admin/orders`) / thẻ KDS mới (`/kds`), nút bật âm thanh.
- Code: `useAlertSound.ts`, `AlertSoundToggle.vue`, `PendingBatchesView.vue`, `KdsBoardView.vue`.
- Quy tắc: so id trước/sau lần tải im lặng; không kêu lần tải đầu/đổi chi nhánh; mặc định tắt, trạng thái không lưu qua tải lại trang.
- Wiki nên cập nhật: trang realtime/FE vận hành; RT-10 dùng lại `beep()`.

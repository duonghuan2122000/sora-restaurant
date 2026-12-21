# Plan RT-09
- `app/fe/src/composables/useAlertSound.ts`: trạng thái bật dùng chung, `enable/disable/beep/beepIfNew`.
- `app/fe/src/components/AlertSoundToggle.vue`: nút bật/tắt.
- Gắn vào `PendingBatchesView.vue` và `KdsBoardView.vue`: so id trước/sau trong `load(silent)`.
- Rủi ro: beep cả khi thăm dò 30s của KDS thấy thẻ mới (chấp nhận, vẫn là thẻ mới).

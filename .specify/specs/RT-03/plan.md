# Kế hoạch: RT-03

- Thêm `app/fe/src/composables/useEcho.ts`: singleton Echo + đếm tham chiếu, `state` ref theo `connection.bind('state_change')`.
  Ánh xạ pusher: `connected`→connected; `initialized|connecting`→connecting; còn lại (`unavailable|failed|disconnected`)→offline.
- Thêm `app/fe/src/components/ConnectionBanner.vue` (class BEM `sora-connection-banner`, `role="alert"`).
- Test: `app/fe/src/__tests__/useEcho.spec.ts` (mock `createEcho`).
- Rủi ro: BR-12 — tự nối lại do pusher-js (mặc định bật); giỏ lưu local thuộc F-11, không đụng.

# Kế hoạch K-02
- `app/fe/src/lib/kdsCards.ts`: fetch, `groupByBatch`, `waitMinutes`, `optionLabels`.
- `app/fe/src/views/kds/KdsBoardView.vue`: màn thẻ; thay view tạm `placeholder/KdsHomeView.vue` trong `router/kds.ts` (giữ tên route `kds-home`).
- Quyết định: thăm dò 30 giây thay realtime; `options` BE trả dạng tự do nên nhận chuỗi hoặc `{name}`.

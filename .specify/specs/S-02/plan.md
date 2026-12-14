# Plan S-02
- Thêm `app/fe/src/lib/serviceBatches.ts` (kiểu + fetchPendingBatches, confirmBatch), theo mẫu `tableSessions.ts`.
- Thêm `app/fe/src/views/admin/PendingBatchesView.vue` theo mẫu `TableSessionsView.vue` (SCSS BEM `sora-`).
- Thêm route `orders` vào `app/fe/src/router/admin.ts`.
- Test: `app/fe/src/__tests__/pending-batches.spec.ts`.
- Quyết định: server là nguồn quyết định; mọi lỗi 409 → báo + load lại. Không polling (RT làm sau).

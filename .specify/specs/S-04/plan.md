# Plan S-04 (chế độ gọn)
- `app/fe/src/lib/serviceBatches.ts`: thêm `updateBatch(branchId, id, body)` (PATCH) và type `BatchPatch`.
- `app/fe/src/views/admin/PendingBatchesView.vue`: chế độ sửa theo lượt (draft qty/note), tính diff, validate client (không bỏ hết món, note ≤ 500), xử lý 409/422.
- Quyết định: validate client chỉ để tiện; server vẫn là nguồn thẩm quyền. Món qty 0 sau lưu biến mất khỏi danh sách (server trả items còn lại; FE lọc qty>0 theo response).
- Test: `app/fe/src/__tests__/pending-batches.spec.ts`.

# S-19 — UI gộp bàn (FE, chế độ gọn)
- `app/fe/src/lib/tableMove.ts`: thêm `mergeSession(branch, phiênĐích, phiênNguồn)` (POST `/branches/{b}/sessions/{id}/merge`, body `{source_session_id}`) và `mergeSources` (bàn có phiên, khác bàn đích).
- `app/fe/src/views/admin/TableMapView.vue`: nút "Gộp bàn" trên bàn có phiên (bàn bấm = bàn ĐÍCH), hộp chọn bàn nguồn, lỗi 409/422 hiện trong hộp, tải lại sơ đồ khi xong.
- Test: `src/__tests__/table-move.spec.ts` (2 ca gộp bàn).
- Quyết định: không xác nhận 2 bước; server kiểm tra lại (422/409).
- Wiki nên cập nhật: trang sơ đồ bàn / lộ trình S-19.

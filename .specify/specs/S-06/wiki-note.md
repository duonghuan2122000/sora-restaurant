# wiki-note S-06 — UI hủy món + chọn lý do

- **Đã làm**: UI hủy món dùng API S-05 (`POST /branches/{b}/order-items/{id}/cancel`) ở 2 màn:
  - `/admin/orders` (Đơn chờ xác nhận): nút "Hủy món" cho từng món Chờ xác nhận (Owner/Manager/Staff), lý do tùy chọn; hủy hết món thì lượt rỗng bị ẩn khỏi danh sách.
  - `/kds` (màn bếp): nút "Hủy món" cho từng món Đang làm, **chỉ Owner/Manager** thấy (Kitchen/Staff không thấy), lý do bắt buộc (BR-09), không hiện ở chế độ "Gộp món".
- **Hộp thoại chọn lý do** (`CancelItemDialog.vue`): gợi ý nhanh "Khách đổi ý", "Làm sai", "Hết nguyên liệu" (BR-09) + ô nhập tự do ≤ 500 ký tự; validate client (bắt buộc/độ dài), server vẫn là chốt cuối. 409/404 (món đã đổi trạng thái/phiên đóng) → báo lỗi + tải lại; 403/422 → hiện lỗi trong hộp thoại, giữ dữ liệu.
- **File code chính**:
  - `app/fe/src/lib/serviceBatches.ts` (`cancelItem`, `CANCEL_REASONS`, `CANCEL_REASON_MAX`, `validateCancelReason`).
  - `app/fe/src/components/admin/CancelItemDialog.vue`.
  - `app/fe/src/views/admin/PendingBatchesView.vue`, `app/fe/src/views/kds/KdsBoardView.vue`.
  - Test: `app/fe/src/__tests__/cancel-item.spec.ts` (mới), cập nhật `pending-batches.spec.ts`, `kds-board.spec.ts`.
- **Quyết định**: lý do tự do có gợi ý BR-09 (không giới hạn danh sách cố định); hủy món Đang làm chỉ qua KDS cho Manager/Owner (chưa có màn chi tiết phiên bàn riêng); lượt chờ xác nhận rỗng bị ẩn ở FE (server vẫn giữ lượt rỗng theo S-05); không đổi `docs/`.
- **Wiki nên cập nhật**: `wiki/nghiep-vu/xu-ly-don-va-kds.md` (UI hủy món: `/admin/orders` + KDS, chọn lý do), `wiki/nghiep-vu/quy-tac-nghiep-vu.md` (BR-09), `wiki/lo-trinh/trang-thai-code.md` (S-06 ✅).

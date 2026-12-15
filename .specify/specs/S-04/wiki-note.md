# wiki-note S-04
- Đã làm: sửa lượt gọi chờ xác nhận trên `/admin/orders` (bớt qty/bỏ món, sửa ghi chú món và ghi chú lượt) qua PATCH S-03.
- File chính: `app/fe/src/lib/serviceBatches.ts` (`updateBatch`), `app/fe/src/views/admin/PendingBatchesView.vue`.
- Quyết định: chỉ gửi phần thay đổi; chặn client bỏ hết món (gợi ý hủy, S-05) và ghi chú > 500; 409 → báo lỗi + tải lại; 422 → hiện lỗi server.
- Test: `app/fe/src/__tests__/pending-batches.spec.ts` (4 ca mới).
- Wiki nên cập nhật: trang FE/quản trị `/admin/orders`, lộ trình S-04 ✅.

# Tasks S-06 — UI hủy món + chọn lý do

- [x] T001 Thêm `cancelItem`, `CANCEL_REASONS`, `CANCEL_REASON_MAX`, `validateCancelReason` vào `app/fe/src/lib/serviceBatches.ts`
- [x] T002 Tạo hộp thoại `app/fe/src/components/admin/CancelItemDialog.vue` (gợi ý lý do + nhập tự do ≤ 500 + validate + lỗi)
- [x] T003 Gắn nút "Hủy món" cho món Chờ xác nhận ở `app/fe/src/views/admin/PendingBatchesView.vue` (lý do tùy chọn; ẩn lượt rỗng; 409 tải lại)
- [x] T004 Gắn nút "Hủy món" cho món Đang làm ở `app/fe/src/views/kds/KdsBoardView.vue` (chỉ owner/manager; bắt buộc lý do)
- [x] T005 Viết test `app/fe/src/__tests__/cancel-item.spec.ts` (dialog, PendingBatchesView, KdsBoardView) và cập nhật mock `pending-batches.spec.ts`
- [x] T006 Chạy `npm run build`, `npm run test:unit`, `npm run lint`; lưu log tổng kết vào `.specify/specs/S-06/evidence/testcases.md`
- [x] T007 Kiểm thử giao diện bằng `agent-browser` + chụp ảnh `.specify/specs/S-06/evidence/result.png` (hoặc ghi rõ lý do nếu môi trường không chạy được)
- [x] T008 Ghi `.specify/specs/S-06/wiki-note.md`

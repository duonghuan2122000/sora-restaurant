# Plan S-06 (chế độ gọn)

- `app/fe/src/lib/serviceBatches.ts`: thêm `cancelItem(branchId, itemId, reason?)` gọi `POST /branches/{b}/order-items/{id}/cancel` (hợp đồng S-05), hằng `CANCEL_REASONS` (BR-09), `CANCEL_REASON_MAX = 500`, `validateCancelReason(reason, required)`.
- `app/fe/src/components/admin/CancelItemDialog.vue`: hộp thoại chọn lý do (theo mẫu `StaffConfirmDialog.vue`): gợi ý nhanh Khách đổi ý/Làm sai/Hết nguyên liệu, ô nhập tự do ≤ 500, lỗi validate, nút Xác nhận hủy/Thôi; phát `confirm(reason: string | null)` và `close`; nhận `busy`/`error` từ cha.
- `app/fe/src/views/admin/PendingBatchesView.vue`: nút "Hủy món" mỗi món Chờ xác nhận; hộp thoại không bắt buộc lý do; thành công thì bỏ món khỏi lượt và bỏ lượt rỗng; 409 → báo lỗi + tải lại.
- `app/fe/src/views/kds/KdsBoardView.vue`: nút "Hủy món" mỗi món Đang làm chỉ cho `owner`/`manager`; hộp thoại bắt buộc lý do; thành công thì bỏ món khỏi thẻ (bỏ thẻ rỗng); lỗi → hiện trong hộp thoại.
- Quyết định: dùng lại lib `serviceBatches.ts` và 1 component chung cho 2 màn; server vẫn là chốt quyền/lý do; 409 tải lại, lỗi khác giữ hộp thoại.
- Rủi ro/BR: BR-09 (món đang làm chỉ Manager/Owner + bắt buộc lý do); test `pending-batches.spec.ts` đang `vi.mock` module nên phải bổ sung `cancelItem` vào mock.
- Test: `app/fe/src/__tests__/cancel-item.spec.ts` (dialog, PendingBatchesView, KdsBoardView); chạy lại toàn bộ vitest + build + lint.

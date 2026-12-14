# wiki-note S-02
- Đã làm: màn `/admin/orders` liệt kê lượt gọi chờ xác nhận và nút Xác nhận (FE).
- File chính: `app/fe/src/lib/serviceBatches.ts`, `app/fe/src/views/admin/PendingBatchesView.vue`, route `orders` trong `app/fe/src/router/admin.ts`.
- Quyết định: 409 (`batch_not_pending`, `session_closed`) → báo lỗi và tải lại danh sách; chưa có realtime/polling (RT-*).
- Test: `app/fe/src/__tests__/pending-batches.spec.ts`; sửa `admin-layout.spec.ts` (số mục nav mờ 2 → 1).
- Wiki nên cập nhật: trang FE/quản trị (route `/admin/orders`), lộ trình S-02 ✅.

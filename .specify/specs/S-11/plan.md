# Plan S-11 (chế độ gọn)
Thêm: `app/fe/src/lib/readyItems.ts`, `views/admin/ReadyItemsView.vue`, `__tests__/ready-items.spec.ts`; sửa `router/admin.ts` (route `ready`), `lib/admin-nav.ts` (mục "Chờ bưng").
Quyết định: nhân bản mẫu PendingBatchesView; hợp đồng giả định GET `/branches/{b}/order-items/ready`, POST `.../{id}/serve`.

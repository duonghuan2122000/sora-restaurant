# P-05 — Màn hàng chờ duyệt (Owner) — ghi chú wiki

- Đã làm: màn `/admin/menu/pending-approvals` (route `ownerOnly`, mục menu "Món chờ duyệt") liệt kê món riêng chi nhánh đang `pending` của chi nhánh hiện tại; Duyệt 1 cú nhấp, Từ chối nhập lý do bắt buộc.
- File chính: `app/fe/src/views/admin/PendingApprovalsView.vue`, `app/fe/src/lib/ownItems.ts`, `app/fe/src/router/admin.ts`, `app/fe/src/lib/admin-nav.ts`, test `app/fe/src/__tests__/pending-approvals-view.spec.ts`.
- Hợp đồng BE (P-04): GET `/branches/{id}/own-items` (lọc `approval_status === 'pending'` ở FE), POST `.../{id}/approve`, POST `.../{id}/reject {reason}` (422 `reason` nếu trống/ >500; 409 `item_not_pending`).
- Quyết định: BE chưa có API gộp theo mọi chi nhánh nên màn chỉ theo chi nhánh đang chọn; 409 thì báo lỗi và tải lại danh sách.
- Wiki nên cập nhật: lo-trinh/giai-doan-pha-2 (P-05), nghiep-vu duyệt món riêng.

# Kế hoạch B-09 (chế độ gọn)
- `app/fe/src/lib/branches.ts`: thêm `pauseBranch`/`reopenBranch`; sửa `STATUS_LABELS` khớp BE (`paused`, `closed`).
- `app/fe/src/views/admin/BranchListView.vue`: nút chuyển trạng thái chỉ Owner, `window.confirm` khi tạm đóng, lỗi 409 hiện qua `notice`.
- `app/fe/src/views/customer/ScanView.vue`: `branch_unavailable` → tiêu đề "Quán đang tạm nghỉ" (nội dung dùng lại thông báo F-03).
- Test: `branch-view.spec.ts`, `customer-scan.spec.ts`.
- Rủi ro: BR-16 do BE chặn, FE chỉ hiển thị lỗi.

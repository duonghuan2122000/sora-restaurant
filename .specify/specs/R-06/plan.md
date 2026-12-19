# Kế hoạch R-06
- BE: `reports.rs` thêm `cancellations` (tổng + trang 50 dòng), route trong `routes/web.rs` (nhóm Owner/Manager + require_branch).
- BE: `table_sessions.rs` đóng bàn ghi `cancelled_by`/`cancelled_at`/`cancel_reason`.
- FE: `lib/cancellations.ts`, `views/admin/CancellationsView.vue`, route + mục nav.
- Rủi ro: quyền chi nhánh, múi giờ VN, dữ liệu hủy cũ thiếu `cancelled_at`.

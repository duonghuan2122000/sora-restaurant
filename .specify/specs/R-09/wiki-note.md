# R-09 — Tổng hợp doanh thu toàn chuỗi (Owner)

- BE: `GET /reports/revenue/chain?from&to` (chỉ Owner; Manager/Staff 403, chưa đăng nhập 401). Tái dùng `revenue_data` của R-01 (cùng định nghĩa doanh thu, mặc định 7 ngày, tối đa 92 ngày, sai ngày 422).
- Response: `{from, to, branches:[{branch_id, code, name, sessions, items, revenue, avg_per_session}], totals}`.
- FE: `views/admin/ChainRevenueView.vue`, route `/admin/reports/chain` (ownerOnly), mục nav "Toàn chuỗi", `fetchChainRevenue` trong `lib/revenue.ts`.
- Test: `app/be/tests/revenue_report.rs::tong_hop_toan_chuoi_chi_owner`, `app/fe/src/__tests__/chain-revenue-view.spec.ts`.
- Quyết định: gọi tuần tự `revenue_data` từng chi nhánh (chuỗi ít chi nhánh), không có group tuần/tháng, mọi chi nhánh kể cả ngừng hoạt động.
- Wiki nên cập nhật: trang báo cáo/doanh thu; lộ trình R-09 -> ✅.

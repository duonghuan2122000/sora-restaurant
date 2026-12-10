# Kế hoạch: R-03

- `app/be/src/http/handlers/reports.rs`: tham số `group`, hàm `bucket_start`, gộp từng ngày vào kỳ ở Rust (SQL giữ nguyên).
- `app/be/tests/revenue_report.rs`: test gom tuần/tháng, group sai.
- `app/fe/src/lib/revenue.ts`, `views/admin/RevenueView.vue`, `__tests__/revenue-view.spec.ts`: ô chọn nhóm.
- Rủi ro: tuần thứ Hai đầu tuần (epoch là thứ Năm); giới hạn 92 ngày giữ nguyên.

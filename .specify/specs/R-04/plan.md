# Kế hoạch: R-04

- `app/be/src/http/handlers/reports.rs`: tách `date_range` (dùng chung với `revenue`), thêm handler `top_items`: một truy vấn gom theo món (LEFT JOIN món đã bán), sắp xếp/cắt `limit` ở Rust.
- `app/be/src/routes/web.rs`: route cạnh `reports/revenue` (cần session cookie).
- `app/be/tests/top_items_report.rs` (mới): tính đúng, bán ế, danh mục, phân quyền, validate.
- Rủi ro: múi giờ UTC+7 cố định; khung giờ lấy theo `order_items.created_at` (lúc gọi món).

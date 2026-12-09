# Kế hoạch: R-01

- `app/be/src/http/handlers/reports.rs` (mới): handler `revenue`, một truy vấn SQL gom theo ngày VN (`closed_at` + 7h), điền ngày trống ở Rust.
- `app/be/src/http/handlers/mod.rs`: `pub mod reports;`.
- `app/be/src/routes/web.rs`: route trong nhóm `require_roles(MANAGEMENT)` + `require_branch` (cần session cookie nên đặt ở web.rs như các route quản trị khác).
- `app/be/tests/revenue_report.rs` (mới): phân quyền, tính đúng, ngày trống, validate.
- Rủi ro: múi giờ cố định UTC+7 (như `services/opening_hours.rs`); tiền là i64.

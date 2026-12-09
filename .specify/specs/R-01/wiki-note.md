# Wiki note: R-01 — API doanh thu theo ngày của chi nhánh

- **Đã làm**: `GET /branches/{branch}/reports/revenue?from&to` (cookie session, owner/manager + `require_branch`, Manager chỉ chi nhánh được giao). Trả `days[]` đủ mọi ngày (ngày trống = 0: `sessions`, `items`, `revenue`, `avg_per_session`) và `totals`.
- **File code chính**: `app/be/src/http/handlers/reports.rs` (mới), `handlers/mod.rs`, `src/routes/web.rs`, `app/be/tests/revenue_report.rs`.
- **Quyết định**: ngày theo giờ VN (UTC+7 cố định) của `closed_at`; mặc định 7 ngày gần nhất, tối đa 92 ngày, sai khoảng/định dạng trả 422; chỉ tính món `served` của phiên `closed`, phiên toàn món hủy vẫn đếm vào `sessions`. Route đặt ở `web.rs` (cần session cookie), không phải `routes/api/reports.rs`.
- **Wiki nên cập nhật**: trang báo cáo/doanh thu ở `wiki/nghiep-vu/`, trang API/route ở `wiki/cong-nghe/`, trạng thái R-01 ở `wiki/lo-trinh/`; R-02 (FE) dùng hợp đồng này.

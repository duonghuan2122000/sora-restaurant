# Wiki note: R-04 — API top món bán chạy / bán ế

- **Đã làm**: `GET /branches/{branch}/reports/top-items?from&to&category_id&hour_from&hour_to&sort=best|worst&by=qty|revenue&limit` (owner/manager + `require_branch`). Trả `items[]` {item_id, name, category_id, qty, revenue}.
- **File code chính**: `app/be/src/http/handlers/reports.rs` (thêm `top_items`, tách `date_range` dùng chung với `revenue`), `src/routes/web.rs`, `app/be/tests/top_items_report.rs`.
- **Quyết định**: chỉ tính món `served` của phiên `closed`; ngày như R-01; khung giờ theo giờ VN của `order_items.created_at` (lúc gọi món); `worst` gồm cả món chưa bán được (doanh số 0); món của chi nhánh = món chung + món riêng chi nhánh, chưa xóa; limit mặc định 10, tối đa 50; sắp xếp ở Rust.
- **Wiki nên cập nhật**: trang báo cáo ở `wiki/nghiep-vu/`, trang API/route ở `wiki/cong-nghe/`, trạng thái R-04 ở `wiki/lo-trinh/`; R-05 (FE) dùng hợp đồng này.

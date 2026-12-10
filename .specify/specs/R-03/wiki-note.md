# Wiki note: R-03

- Đã làm: `revenue` nhận `group=day|week|month`; FE có ô "Xem theo".
- File chính: `app/be/src/http/handlers/reports.rs` (`bucket_start`), `app/fe/src/views/admin/RevenueView.vue`, `app/fe/src/lib/revenue.ts`.
- Quy tắc: tuần bắt đầu thứ Hai (giờ VN); `date` = ngày đầu kỳ; kỳ biên chỉ tính phần trong khoảng from..to; response có thêm `group`.
- Quyết định tự chọn: mở rộng endpoint R-01 thay vì endpoint mới; không đổi giới hạn 92 ngày.
- Wiki nên cập nhật: trang báo cáo doanh thu (API + màn).

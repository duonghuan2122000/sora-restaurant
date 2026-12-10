# Wiki note: R-08 — Xuất CSV doanh thu

- **Đã làm**: `GET /branches/{branch}/reports/revenue/export?from&to&group` ghi CSV vào bucket riêng tư (đĩa `private`) và trả `{url, filename, expires_in: 300}` với URL tạm 5 phút.
- **File code chính**: `app/be/src/http/handlers/reports.rs`, `src/routes/web.rs`, `src/config/filesystems.rs` (mới), `tests/revenue_report.rs`.
- **Quyết định**: đĩa `private` dùng chung endpoint/khóa `AWS_*` của `s3`, bucket lấy từ `AWS_PRIVATE_BUCKET` (Garage: `sora-private`); dùng GET thay POST cho gọn; file không tự xóa (nên đặt lifecycle bucket); chỉ xuất doanh thu theo ngày/tuần/tháng, chưa có top món.
- **Chưa kiểm tra**: chạy thật với Garage (test dùng `storage::fake`).
- **Wiki nên cập nhật**: trang báo cáo/doanh thu, trang lưu file Garage (cấu hình `AWS_PRIVATE_BUCKET`), trạng thái R-08 ở lộ trình.

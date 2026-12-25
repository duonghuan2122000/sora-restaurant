# Kế hoạch triển khai: T-02

**Chế độ**: gọn (Giờ = 2, 1 làn BE, không điểm cần làm rõ).

## File sẽ sửa

- `app/be/src/http/handlers/reports.rs` — `chain_revenue`: thay vòng lặp gọi `revenue_data()` theo chi nhánh bằng 1 câu `SELECT branch_id, ... GROUP BY ts.branch_id` gộp.
- `app/be/tests/revenue_report.rs` — thêm test `khong_n_cong_1_khi_tang_so_chi_nhanh` + helper `plain_branch`.

## Quyết định kỹ thuật chính

- Đếm query bằng `db::listen` (hook toàn cục của Laravel for Rust), lọc theo tiền tố SQL duy nhất của 2 câu lệnh trong `chain_revenue` (khác hẳn SQL của `revenue_data`) để không lẫn với query của test khác chạy song song.
- Không dùng lại `revenue_data()` cho từng chi nhánh trong `chain_revenue` nữa; viết câu SQL tổng hợp riêng (cùng điều kiện lọc served/closed và khoảng ngày) rồi map theo `branch_id` — vẫn dùng chung hàm `totals()`/`date_range()`/`fmt_day()` để không lệch định nghĩa doanh thu.

## Rủi ro / BR liên quan

- R-09 (báo cáo tổng hợp toàn chuỗi) — không đổi response/API, chỉ đổi cách lấy dữ liệu.
- Rủi ro: câu SQL gộp phải cùng điều kiện (status served/closed, khoảng ngày giờ VN) với `revenue_data` — đã đối chiếu test cũ `tong_hop_toan_chuoi_chi_owner` vẫn qua để xác nhận không lệch số.

# Wiki note — T-02

**Đã làm**: Thêm test hồi quy chặn N+1 ở `GET /reports/revenue/chain` (R-09) và sửa luôn N+1 thật đang tồn tại ở handler (trước đây gọi `revenue_data()` trong vòng lặp theo từng chi nhánh — mỗi chi nhánh 1 câu SQL).

**File code chính**:
- `app/be/src/http/handlers/reports.rs` — hàm `chain_revenue`: nay chỉ chạy 2 câu SQL cố định (danh sách chi nhánh + 1 câu `GROUP BY ts.branch_id` gộp doanh thu mọi chi nhánh), không phụ thuộc số chi nhánh N.
- `app/be/tests/revenue_report.rs` — test `khong_n_cong_1_khi_tang_so_chi_nhanh`: đếm query qua `db::listen`, seed 1 rồi 10 chi nhánh, assert số câu lệnh không đổi (= 2).

**Quyết định/quy tắc mới**:
- Mẫu đếm query trong test: dùng `db::listen` + lọc theo tiền tố SQL duy nhất của handler đang test (vì `db::listen` đăng ký toàn cục, `cargo test` chạy song song) — có thể tái dùng cho các test N+1 khác (vd. nếu sau này thêm báo cáo tổng hợp khác).
- `chain_revenue` không còn tái dùng `revenue_data()` theo từng chi nhánh; có câu SQL tổng hợp riêng cùng điều kiện lọc (served/closed, khoảng ngày giờ VN) — khi sửa định nghĩa doanh thu ở `revenue_data`, nhớ sửa cả câu SQL gộp này cho khớp.

**Trang wiki nên cập nhật**: trang nghiệp vụ/kỹ thuật về làn R (báo cáo) — ghi chú `chain_revenue` dùng 1 query gộp, không lặp theo chi nhánh; và trang (nếu có) về quy ước viết test hồi quy hiệu năng (N+1) trong `app/be`.

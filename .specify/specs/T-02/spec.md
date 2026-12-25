# Đặc tả tính năng: Test chặn hồi quy N+1 ở báo cáo tổng hợp toàn chuỗi

**Mã PBI**: T-02
**Hạng mục lộ trình**: T-02
**Ngày tạo**: 2026-12-25
**Trạng thái**: Nháp

## Mô tả tổng quan

`GET /reports/revenue/chain` (R-09, handler `chain_revenue` trong `app/be/src/http/handlers/reports.rs`) tổng hợp doanh thu mọi chi nhánh cho Owner. Cần một test hồi quy đảm bảo số câu lệnh SQL thực thi không tăng tuyến tính theo số chi nhánh — chặn việc ai đó sau này vô tình thêm lại vòng lặp gọi `revenue_data()` theo từng chi nhánh (N+1).

Khi viết test phát hiện code **hiện tại thực sự đang N+1** (`chain_revenue` gọi `revenue_data()` trong vòng lặp `for row in &rows`), nên đã sửa luôn trong cùng hạng mục: gộp doanh thu mọi chi nhánh thành một câu `SELECT ... GROUP BY ts.branch_id` duy nhất thay vì lặp.

## Yêu cầu chức năng

- Test (`cargo test`, không cần agent-browser) đếm số câu lệnh SQL của `chain_revenue` qua `db::listen` (hook query của Laravel for Rust), lọc đúng 2 câu lệnh riêng của handler này (danh sách chi nhánh + doanh thu gộp) để tránh đếm nhầm câu lệnh của request khác chạy song song (`cargo test` chạy test song song, `db::listen` đăng ký toàn cục).
- Seed 1 chi nhánh → gọi API → đếm = 2. Seed thêm 9 chi nhánh (tổng 10) → gọi lại → đếm vẫn = 2 (không tăng theo N).
- Sửa `chain_revenue` để không còn N+1 thật: 1 câu truy vấn gộp theo `branch_id` thay vì N câu lặp theo chi nhánh.

## Phạm vi

Chỉ hạng mục này (test hồi quy N+1 + sửa N+1 thật ở `chain_revenue`), làm xong dưới 4 giờ. Không đổi định nghĩa doanh thu, không đổi API response.

## Tiêu chí hoàn thành

- Test đỏ nếu code quay lại gọi `revenue_data()` trong vòng lặp theo chi nhánh (đã xác nhận bằng cách tạm revert sửa đổi và chạy lại test).
- `cargo fmt --check`, `cargo clippy --all-targets -- -D warnings`, `cargo test` đều qua.

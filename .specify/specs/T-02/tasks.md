# Tasks: T-02

- [x] T001 Sửa N+1 thật ở `chain_revenue` (`app/be/src/http/handlers/reports.rs`): gộp doanh thu mọi chi nhánh thành 1 câu `SELECT ... GROUP BY ts.branch_id`.
- [x] T002 [P] Viết test hồi quy `khong_n_cong_1_khi_tang_so_chi_nhanh` đếm query qua `db::listen` trong `app/be/tests/revenue_report.rs` (seed 1 rồi 10 chi nhánh, assert số câu lệnh không tăng).
- [x] T003 Xác nhận test đỏ khi N+1 thật tồn tại: tạm revert `reports.rs` (`git stash`), chạy lại test, xác nhận FAILED, khôi phục lại bản sửa.
- [x] T004 Chạy `cargo fmt --check`, `cargo clippy --all-targets -- -D warnings`, `cargo test` toàn repo `app/be`, ghi log vào `.specify/specs/T-02/evidence/cargo-test.log` làm bằng chứng.

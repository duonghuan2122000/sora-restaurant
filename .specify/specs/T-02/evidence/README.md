# Bằng chứng T-02

- `cargo-test.log` — toàn bộ `cargo test` ở `app/be`: tất cả suite đều `ok`, gồm test mới `khong_n_cong_1_khi_tang_so_chi_nhanh` (file `tests/revenue_report.rs`).
- Đã xác nhận test đỏ khi N+1 thật còn tồn tại: tạm `git stash` riêng phần sửa ở `reports.rs` rồi chạy `cargo test --test revenue_report khong_n_cong_1` → `FAILED` với thông báo `left: 1, right: 2` (1 chi nhánh đáng lẽ 2 câu lệnh nhưng chỉ đếm được 1 vì listener lọc không khớp SQL cũ — đúng như kỳ vọng N+1 sẽ không khớp mẫu SQL gộp mới). Sau đó khôi phục lại bản sửa, chạy lại toàn bộ test đều `ok`.
- `cargo fmt --check` và `cargo clippy --all-targets -- -D warnings` đều qua, không có cảnh báo.

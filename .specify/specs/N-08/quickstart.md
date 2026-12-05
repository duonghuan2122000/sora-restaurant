# Khởi động nhanh: N-08 — Lưu trữ thương hiệu và chi nhánh

1. `cd app/be && cargo run -- migrate` trên CSDL sạch → bảng `brand_settings` và `branches` xuất hiện đúng cột (đối chiếu `data-model.md`).
2. `cargo run -- migrate:rollback` rồi `cargo run -- migrate` lại → chạy lại không lỗi (FR-006).
3. Chèn thử 1 dòng `branches` chỉ với `code`, `name` (qua `INSERT` thủ công hoặc test) → đọc lại thấy `auto_confirm = false`, `ordering_enabled = true`, `status = 'active'` (SC-002).
4. Chèn thêm 1 dòng `branches` cùng `code` vừa dùng ở bước 3 → bị DB từ chối do ràng buộc unique (SC-003).
5. Chèn `opening_hours`/`holidays` dạng JSON tuỳ ý, đọc lại → nội dung giữ nguyên.
6. `cargo test` (có test tích hợp cho các kịch bản trên) đều qua trên CSDL test (`.refresh_database()`).

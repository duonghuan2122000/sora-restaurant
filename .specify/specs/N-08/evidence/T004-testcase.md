# Test case: T004 — Feature test `brand_settings_and_branches.rs`

| # | Kịch bản | Input | Kỳ vọng | Kết quả |
|---|----------|-------|---------|---------|
| 1 | Migrate tạo đủ cột | Chạy migration trên DB sạch | `brand_settings` có `id,name,logo_url,cover_url,brand_color,created_at,updated_at`; `branches` có `id,code,name,address,phone,opening_hours,holidays,ordering_enabled,auto_confirm,status,created_at,updated_at` | PASS |
| 2 | Chi nhánh mới chỉ với code+name | `INSERT INTO branches (code, name) VALUES ('q1', 'Chi nhánh Quận 1')` | `ordering_enabled=true`, `auto_confirm=false`, `status='active'` | PASS |
| 3 | Mã chi nhánh trùng bị từ chối | Insert `code='q1'` hai lần | Lần 2 trả lỗi (vi phạm unique) | PASS |
| 4 | JSON giữ nguyên sau khi đọc lại | Insert `opening_hours`, `holidays` dạng JSON | Đọc lại bằng đúng nội dung JSON đã lưu | PASS |

Lệnh chạy: `cargo test --test brand_settings_and_branches` → `test result: ok. 4 passed; 0 failed`.
Log đầy đủ: xem `T007-cargo-test.log` (chứa cả 4 test này trong lượt `cargo test` toàn bộ).

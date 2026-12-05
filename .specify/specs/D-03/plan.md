# Kế hoạch D-03

- Migration `app/be/database/migrations/2026_12_05_000020_create_tables_table.rs`: bảng `tables`, unique `(branch_id, name_key)` và `qr_token`, FK `area_id` → `areas` (restrict).
- `src/services/tables.rs`: `clean_name`, `name_key`, `check_seats`, `new_token` (`laravel::str::random(24)`) + unit test.
- `src/services/areas.rs`: `count_tables` đếm bàn thật (nối D-01).
- `src/http/handlers/tables.rs`: index/show/store/update/destroy theo mẫu `areas.rs`; `checked_input` gộp validate (tạo: khu vực bắt buộc; sửa: trường vắng giữ giá trị cũ); tạo bàn thử lại tối đa 3 lần nếu token đụng unique.
- `src/routes/web.rs`: 5 route trong nhóm `MANAGEMENT + require_branch`, cùng nơi route areas (`routes/api/tables.rs` là nhóm tiền tố /api công khai nên không dùng).
- Rủi ro: tên trùng khi hai yêu cầu đồng thời → unique index chặn, trả 422 theo trường.
- Test: `tests/tables.rs` (5 test tích hợp), unit trong service.

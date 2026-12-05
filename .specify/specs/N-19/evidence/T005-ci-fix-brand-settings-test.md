# Sửa test `brand_settings_and_branches` cho CI thật

Lần chạy CI đầu của PR N-19 (`.github/workflows/be-ci.yml`) thất bại ở bước **Test**:
`migrate_tao_du_cot_brand_settings_va_branches` panic với
`no column found for name: column_name`.

## Nguyên nhân

Test cũ (từ N-08) đọc tên cột bằng raw SQL vào `information_schema.columns` và lấy giá trị
qua `try_get::<String>("column_name")`. Tên cột trả về trong result set phân biệt hoa/thường
theo driver: MariaDB cục bộ (dùng khi N-08/N-09 viết test) trả `column_name` (chữ thường, khớp
cách viết trong câu SQL), còn MySQL 8.4 thật trên service container của GitHub Actions trả
`COLUMN_NAME` (hoa, theo catalog chính thức của `information_schema`). `try_get` so khớp tên
cột phân biệt hoa/thường nên lỗi "no column found" trên MySQL thật dù chạy đúng trên MariaDB.

## Cách sửa

Thay raw SQL vào `information_schema` bằng API cross-dialect có sẵn của framework:
`AnyConnection::schema().has_columns(table, [cột...])` (xem `docs/schema.md` mục
"Inspecting the schema"), không phụ thuộc cách driver trả tên cột.

## Kiểm chứng

- `cargo +stable test --test brand_settings_and_branches`: 4/4 test qua (MariaDB cục bộ).
- `cargo +stable test` (toàn bộ): mọi test qua, 0 failed.
- `cargo +stable fmt --check`: qua.
- `cargo +stable clippy --all-targets -- -D warnings`: qua.

Chưa chạy lại trên GitHub Actions thật (MySQL 8.4) — cần xem lần chạy CI tiếp theo của PR để
xác nhận hết lỗi case-sensitivity, vì môi trường cục bộ chỉ có MariaDB.

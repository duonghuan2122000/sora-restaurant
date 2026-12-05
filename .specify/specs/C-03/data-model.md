# Mô hình dữ liệu C-03

Bảng `menu_items`:

| Cột | Kiểu | Ghi chú |
| --- | --- | --- |
| id | bigint PK | |
| branch_id | bigint null FK branches | null = menu chung |
| category_id | bigint FK categories | bắt buộc |
| name, name_key | string | name_key = tên chữ thường |
| price | bigint unsigned | VNĐ nguyên, mặc định 0 |
| compare_price | bigint unsigned null | giá gốc |
| description | text null | |
| labels | string null | ví dụ `new,spicy` (new, best, spicy, veg, special) |
| station | string | `kitchen`/`bar`/`counter`, mặc định `kitchen` |
| status | string | `on_sale`/`sold_out`/`hidden`, mặc định `on_sale` |
| time_from, time_to | string null | `HH:MM` |
| sort | int unsigned | thứ tự trong danh mục |
| deleted_at | timestamp null | xóa mềm |
| created_at, updated_at | timestamps | |

Chỉ mục: (`category_id`,`deleted_at`,`sort`), (`name_key`).
Món "còn" = `deleted_at IS NULL`. `count_items(category_id)` đếm món còn của danh mục.

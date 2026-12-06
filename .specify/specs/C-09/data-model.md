# Mô hình dữ liệu: C-09

## `option_groups`

| Cột | Kiểu | Ghi chú |
|---|---|---|
| id | bigint PK | |
| name | string | 1–60 ký tự |
| min_select | int unsigned | 0 = không bắt buộc, ≥1 = bắt buộc |
| max_select | int unsigned | ≥ min_select |
| sort | int unsigned default 0 | thứ tự hiển thị nhóm (dùng chung, không gắn món ở hạng mục này) |
| deleted_at | timestamp nullable | xóa mềm |
| created_at/updated_at | timestamp | |

Luật hợp lệ: `name` không rỗng, ≤60 ký tự; `min_select <= max_select`; cả hai ≥ 0.

## `options`

| Cột | Kiểu | Ghi chú |
|---|---|---|
| id | bigint PK | |
| group_id | bigint FK → option_groups, cascade khi xóa cứng (không dùng vì xóa mềm) | |
| name | string | 1–60 ký tự |
| price_delta | int (VNĐ) default 0 | ≥ 0 |
| sold_out | boolean default false | |
| sort | int unsigned default 0 | thứ tự trong nhóm |
| deleted_at | timestamp nullable | xóa mềm |
| created_at/updated_at | timestamp | |

Luật hợp lệ: `name` không rỗng, ≤60 ký tự; `price_delta >= 0` và là số nguyên.

Quan hệ: 1 `option_groups` → N `options`. Không có quan hệ tới `menu_items` ở hạng mục này (C-11 sẽ thêm bảng nối `item_option_groups`).

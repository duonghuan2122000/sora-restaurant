# Mô hình dữ liệu C-01

Bảng `categories`:

| Cột | Kiểu | Ghi chú |
|---|---|---|
| id | bigint PK | |
| branch_id | bigint null, FK branches | null = chung; API hiện chỉ tạo bản ghi chung |
| name | string(60) | 1–60 ký tự sau trim |
| name_key | string(60) | tên chữ thường, để kiểm trùng |
| sort | unsigned int | thứ tự hiển thị, mặc định cuối |
| visible | boolean default true | ẩn/hiện |
| time_from | string null | "HH:MM" |
| time_to | string null | đủ cả hai hoặc cùng null; khác nhau |
| deleted_at | timestamp null | xóa mềm |
| created_at, updated_at | timestamps | |

Index: (`deleted_at`, `sort`), (`name_key`).

Luật: tên không trùng (bỏ qua đã xóa, `branch_id` null); xóa chỉ khi không còn món.

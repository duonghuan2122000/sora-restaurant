# Mô hình dữ liệu: D-01

Bảng `areas` (docs/nghiep-vu.md mục 8: id, branch_id, name, sort):

| Cột | Kiểu | Ghi chú |
| --- | --- | --- |
| id | bigint PK | |
| branch_id | bigint FK → branches.id | cascade on delete |
| name | string | 1–60 ký tự |
| name_key | string | chữ thường của `name`, dùng chặn trùng |
| sort | int unsigned, default 0 | thứ tự hiển thị 1..n |
| created_at, updated_at | timestamp | |

Index: unique `(branch_id, name_key)`; index `(branch_id, sort)`.

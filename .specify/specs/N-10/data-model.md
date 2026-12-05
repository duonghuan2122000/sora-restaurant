# Mô hình dữ liệu: N-10

## `audit_logs`

| Cột | Kiểu | Ràng buộc |
|---|---|---|
| id | bigint tự tăng | khóa chính |
| branch_id | bigint | nullable, FK `branches.id`, null khi xóa |
| user_id | bigint | nullable, FK `users.id`, null khi xóa |
| action | string | bắt buộc (vd `order_item.cancel`, `price.update`) |
| entity | string | bắt buộc (vd `order_item`, `menu_item`) |
| entity_id | string | nullable |
| before | JSON | nullable |
| after | JSON | nullable |
| at | timestamp | mặc định thời điểm hiện tại |

Chỉ mục: `(branch_id, at)`, `(entity, entity_id)`. `entity_id` là chuỗi để chứa được mọi loại khóa.

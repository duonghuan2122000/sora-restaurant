# Hợp đồng API C-01 (nhóm web, cần session + Owner)

Đối tượng danh mục: `{id, name, sort, visible, time_from: "HH:MM"|null, time_to: "HH:MM"|null}`

| Method | Đường dẫn | Body | Thành công |
|---|---|---|---|
| GET | `/menu/categories` | — | 200 `[danh mục...]` (cả ẩn, theo `sort,id`) |
| GET | `/menu/categories/{id}` | — | 200 đối tượng |
| POST | `/menu/categories` | `{name, visible?, time_from?, time_to?}` | 201 đối tượng |
| PUT | `/menu/categories/{id}` | `{name?, visible?, time_from?, time_to?}` (trường có mặt mới đổi; `null` ở khung giờ = xóa) | 200 đối tượng |
| DELETE | `/menu/categories/{id}` | — | 204 |

Lỗi: 401 `unauthenticated`; 403 `forbidden`; 404 `not_found`; 422 `validation_failed` (`errors.name`, `errors.time_from`, `errors.time_to`); 409 `category_not_empty` (xóa khi còn món).

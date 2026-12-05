# Hợp đồng API: khu vực (D-01)

Mọi route: session cookie, vai trò Owner/Manager, `{branch}` do `require_branch` kiểm. Lỗi chuẩn như các API khác (401 chưa đăng nhập, 403 sai vai trò/chi nhánh, 404, 422 theo trường).

Đối tượng `Area`: `{ "id": 1, "name": "Tầng 1", "sort": 1 }`

| Method | Đường dẫn | Body | Kết quả |
| --- | --- | --- | --- |
| GET | `/branches/{branch}/areas` | — | 200 `Area[]` theo `sort, id` |
| POST | `/branches/{branch}/areas` | `{name}` | 201 `Area`; 422 `name` rỗng/>60/trùng |
| PUT | `/branches/{branch}/areas/{id}` | `{name}` | 200 `Area`; 404 nếu khu vực không thuộc chi nhánh |
| POST | `/branches/{branch}/areas/reorder` | `{ids:[...]}` | 200 `Area[]` theo thứ tự mới; 422 `ids` thiếu/thừa/trùng |
| DELETE | `/branches/{branch}/areas/{id}` | — | 204; 409 `area_not_empty` nếu còn bàn |

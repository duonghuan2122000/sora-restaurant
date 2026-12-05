# Hợp đồng API: bàn (D-03)

Session cookie, Owner/Manager, `{branch}` do `require_branch` kiểm. Lỗi: 401, 403, 404, 422 theo trường.

`Table`: `{ id, area_id, name, seats, qr_token, active }`

| Method | Đường dẫn | Body | Kết quả |
| --- | --- | --- | --- |
| GET | `/branches/{branch}/tables` | — | 200 `Table[]` theo `area_id, id` |
| GET | `/branches/{branch}/tables/{id}` | — | 200 `Table`; 404 |
| POST | `/branches/{branch}/tables` | `{name, area_id, seats?=4, active?=true}` | 201 `Table` kèm token mới; 422 |
| PUT | `/branches/{branch}/tables/{id}` | các trường như trên, tùy chọn | 200 `Table` (token giữ nguyên); 404/422 |
| DELETE | `/branches/{branch}/tables/{id}` | — | 204 |

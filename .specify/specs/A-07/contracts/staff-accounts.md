# Hợp đồng API: nhân viên (A-07)

Tất cả cần đăng nhập (cookie session) với vai trò `owner` hoặc `manager`. Lỗi: 401 `unauthenticated`, 403 `forbidden`, 404 `not_found`, 422 `validation_failed` (`errors` theo trường).

## Đối tượng nhân viên

```json
{
  "id": 7, "name": "Lan", "email": "lan@sora.test", "phone": "0900000001",
  "role": "staff", "active": true,
  "branches": [{"id": 1, "code": "sora-q1", "name": "Sora Q1", "station": null}]
}
```

## GET /users

Query: `role` (manager|staff|kitchen), `branch` (id chi nhánh), `active` (true|false), `q` (từ khóa), `page` (mặc định 1), `per_page` (mặc định 20, tối đa 100).
200: `{"data": [nhân viên...], "page": 1, "per_page": 20, "total": 3}` sắp theo `id`. Manager lọc `branch` ngoài phạm vi → 403.

## POST /users

Body: `name`, `email?`, `phone?` (ít nhất một), `password` (≥ 8), `role` (manager|staff|kitchen), `branches` (mảng id, ≥ 1).
201: nhân viên vừa tạo. Manager: vai trò manager hoặc chi nhánh ngoài phạm vi → 403.

## PATCH /users/{user}

Body (mọi trường tùy chọn): `name`, `email`, `phone`, `role` (chỉ Owner), `branches`.
200: nhân viên sau khi sửa. Người không tồn tại: Owner 404, Manager 403. Người ngoài phạm vi/Owner-account: 403.

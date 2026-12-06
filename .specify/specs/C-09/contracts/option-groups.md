# Hợp đồng API: C-09 — Nhóm tùy chọn & lựa chọn

Tất cả endpoint yêu cầu đăng nhập vai trò **Owner** (`require_roles(OWNER)`), nhóm route `web.rs` cạnh `menu/categories`.

## Nhóm tùy chọn

- `GET /menu/option-groups` → `200` danh sách nhóm (chưa xóa), mỗi nhóm kèm mảng `options` (chưa xóa, sắp theo `sort`).
- `POST /menu/option-groups` body `{ name, min_select, max_select }` → `201` nhóm vừa tạo (chưa có lựa chọn).
- `GET /menu/option-groups/{id}` → `200` nhóm + `options`, hoặc `404`.
- `PUT /menu/option-groups/{id}` body từng phần `{ name?, min_select?, max_select? }` → `200` nhóm sau khi sửa.
- `DELETE /menu/option-groups/{id}` → `204`; xóa mềm nhóm **và** toàn bộ `options` bên trong.

## Lựa chọn trong nhóm

- `POST /menu/option-groups/{group}/options` body `{ name, price_delta }` → `201` lựa chọn vừa tạo (thêm vào cuối, `sort` tự tăng).
- `PUT /menu/option-groups/{group}/options/{id}` body từng phần `{ name?, price_delta?, sold_out? }` → `200` lựa chọn sau khi sửa.
- `POST /menu/option-groups/{group}/options/reorder` body `{ ids: [...] }` (toàn bộ id lựa chọn chưa xóa trong nhóm, thứ tự mới) → `200` danh sách lựa chọn sau khi sắp lại.
- `DELETE /menu/option-groups/{group}/options/{id}` → `204`; xóa mềm lựa chọn.

## Lỗi

- `422` với `InvalidInput` theo từng field khi: tên rỗng/quá 60 ký tự, `min_select > max_select`, `min_select`/`max_select` âm, `price_delta` âm hoặc không phải số nguyên.
- `404` khi không tìm thấy nhóm/lựa chọn (đã xóa mềm hoặc không tồn tại, hoặc lựa chọn không thuộc nhóm trên URL).

## Nhật ký (audit)

Ghi `option_group.create/update/delete` và `option.create/update/delete` theo cùng chuẩn `AuditEntry` đang dùng cho `category.*`.

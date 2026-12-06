# Đặc tả: Gắn nhóm tùy chọn vào món

**Mã PBI**: C-11
**Hạng mục lộ trình**: C-11
**Phạm vi**: BE, 2 giờ. Phụ thuộc: C-03, C-09 (đã xong).

## Yêu cầu

- FR-001: bảng `item_option_groups` (item_id, group_id, sort) nhiều-nhiều, mỗi cặp món-nhóm duy nhất.
- FR-002: Owner xem danh sách nhóm (kèm lựa chọn) đang gắn vào một món, theo `sort`.
- FR-003: Owner gắn nhóm vào món (thêm cuối); gắn trùng → 409; món/nhóm không tồn tại hoặc đã xóa → 404; thiếu `group_id` → 422.
- FR-004: Owner bỏ gắn (nhóm vẫn còn); chưa gắn → 404.
- FR-005: Owner sắp lại thứ tự bằng `ids` đủ mọi nhóm đang gắn; sai tập → 422.
- FR-006: Nhóm đã xóa mềm không hiện trong món. Vai trò khác Owner → 403, chưa đăng nhập → 401.
- Ghi audit `item_option_group.attach/detach/reorder`.

## Hợp đồng

- `GET /menu/items/{id}/option-groups` → 200 mảng nhóm.
- `POST /menu/items/{id}/option-groups` `{group_id}` → 201 mảng nhóm.
- `POST /menu/items/{id}/option-groups/reorder` `{ids}` → 200 mảng nhóm.
- `DELETE /menu/items/{id}/option-groups/{group}` → 204.

Không còn điểm cần làm rõ.

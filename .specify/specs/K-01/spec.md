# K-01 API món cần làm theo trạm (BE)
**Mã PBI**: K-01
**Hạng mục lộ trình**: K-01
Chỉ món của trạm, chi nhánh mình; cũ nhất lên đầu. Phụ thuộc S-01, A-08.

## Hợp đồng
`GET /branches/{branch}/kitchen/items[?station=kitchen|bar|counter]` (nhóm web, session).
- Quyền: kitchen, manager, owner; đúng chi nhánh được giao (403 nếu không; Owner 404 nếu chi nhánh không tồn tại).
- Kitchen: trạm lấy từ `user_branches.station`, bỏ qua `?station`. Owner/Manager: bắt buộc `?station`.
- 200: mảng `{id, batch_id, session_id, table_name, name, qty, note, options, batch_note, cooking_at}`; chỉ món `cooking` của phiên `open`, `menu_items.station` = trạm, sắp `cooking_at, id` tăng dần.
- 422 `station` khi thiếu/sai trạm (kể cả Kitchen chưa có trạm); 401 chưa đăng nhập; 403 staff/sai chi nhánh.

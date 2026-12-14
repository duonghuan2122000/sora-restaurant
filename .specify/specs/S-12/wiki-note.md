# Wiki note S-12
Đã làm: `GET /api/branches/{branch}/table-map` (Owner/Manager/Staff đúng chi nhánh; bếp/chi nhánh khác 403).
Code: `app/be/src/http/handlers/table_map.rs`, route trong `routes/web.rs`, test `tests/table_map.rs`.
Quyết định: "gọi nhân viên" = có service_request `pending` (mọi loại) ở phiên mở; ưu tiên calling > pending_confirm > occupied > empty; chỉ bàn active; khu vực rỗng vẫn trả; không polling/realtime (RT làm riêng).

Hợp đồng (200):
```json
[{"id":1,"name":"Sảnh","tables":[
 {"id":10,"name":"B01","seats":4,"status":"empty|occupied|pending_confirm|calling",
  "session_id":5|null,"opened_at":"2026-12-14 10:00:00"|null,"seated_minutes":30|null,"items_count":2}]}]
```
`items_count` = tổng qty món chưa hủy (0 khi bàn trống). Khu vực theo `sort`, bàn theo tên.
Wiki nên cập nhật: trang nghiệp vụ phục vụ/sơ đồ bàn, lộ trình (S-12 ✅).

# wiki-note S-13
- Đã làm: màn `/admin/table-map` sơ đồ bàn theo khu vực, 4 màu trạng thái.
- Code: `app/fe/src/lib/tableMap.ts`, `views/admin/TableMapView.vue`, `router/admin.ts`, `lib/admin-nav.ts`.
- Hợp đồng S-12 (đã khớp BE, PR #184): GET `/branches/{b}/table-map` → khu vực kèm bàn {id, name, seats, status empty|occupied|pending_confirm|calling, session_id, opened_at, seated_minutes, items_count}.
- Quy tắc: ưu tiên màu gọi > chờ xác nhận > có khách. Chưa realtime.
- Wiki nên cập nhật: lo-trinh/trang-thai-code.md.

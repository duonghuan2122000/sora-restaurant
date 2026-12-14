# wiki-note S-13
- Đã làm: màn `/admin/table-map` sơ đồ bàn theo khu vực, 4 màu trạng thái.
- Code: `app/fe/src/lib/tableMap.ts`, `views/admin/TableMapView.vue`, `router/admin.ts`, `lib/admin-nav.ts`.
- Giả định hợp đồng (BE S-12 chưa có): GET `/branches/{b}/table-map` → khu vực kèm bàn {id, name, status free|occupied, opened_at, items_total, has_call, has_pending}.
- Quy tắc: ưu tiên màu gọi > chờ xác nhận > có khách. Chưa realtime.
- Wiki nên cập nhật: lo-trinh/trang-thai-code.md.

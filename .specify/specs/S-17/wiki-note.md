# wiki-note S-17
- Đã làm: nút "Chuyển bàn" trên bàn có phiên ở `/admin/table-map`; panel chọn bàn trống đích, xác nhận, lỗi 409/422 hiện tại chỗ.
- Code: `app/fe/src/lib/tableMove.ts`, `views/admin/TableMapView.vue`, test `__tests__/table-move.spec.ts`.
- Hợp đồng giả định S-16: POST `/branches/{b}/sessions/{id}/move` body `{table_id}`; 409/422 khi bàn đích không trống. Cần đối chiếu khi S-16 merge.
- Quy tắc: chỉ liệt kê bàn `status === 'empty'` (mọi khu vực).
- Wiki nên cập nhật: lo-trinh/trang-thai-code.md.

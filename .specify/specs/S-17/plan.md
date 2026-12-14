# Plan S-17
- Thêm `app/fe/src/lib/tableMove.ts`: ghi hợp đồng giả định, `moveSession`, `emptyTables(areas, excludeId)`.
- Sửa `app/fe/src/views/admin/TableMapView.vue`: nút "Chuyển bàn" trên bàn có phiên, panel chọn bàn đích (select), xác nhận, lỗi, tải lại.
- Test `app/fe/src/__tests__/table-move.spec.ts`.
- Rủi ro: hợp đồng BE có thể lệch khi S-16 merge; chỉ sửa trong `tableMove.ts`.

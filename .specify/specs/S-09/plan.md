# Plan S-09
- `app/fe/src/lib/tableSessions.ts`: kiểu, gọi API, `canReopen`.
- `app/fe/src/views/admin/TableSessionsView.vue`: danh sách + đóng/mở lại; route `/admin/table-sessions`, mục nav.
- Test: `app/fe/src/__tests__/table-sessions.spec.ts`.
- Rủi ro: hợp đồng S-07/S-08 là giả định; lệch thì sửa `tableSessions.ts`.

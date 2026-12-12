# wiki-note S-09
- Đã làm: màn `/admin/table-sessions` đóng bàn (có xác nhận) và mở lại (Manager/Owner, trong 10 phút).
- Code: `app/fe/src/lib/tableSessions.ts`, `views/admin/TableSessionsView.vue`, `router/admin.ts`, `lib/admin-nav.ts`.
- Giả định hợp đồng (BE S-07/S-08 chưa có): GET `/branches/{b}/sessions`; POST `.../{id}/close` (409 `session_has_pending_items`); POST `.../{id}/reopen` (409 `reopen_window_expired`).
- Trang wiki nên cập nhật: lo-trinh/trang-thai-code.md, prototype/ nếu có.

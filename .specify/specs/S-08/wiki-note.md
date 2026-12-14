# wiki-note S-08
- Đã làm: `POST /branches/{b}/sessions/{id}/reopen` (Manager/Owner), mở lại phiên đóng <= 10 phút, audit `session.reopen`.
- Code: `app/be/src/http/handlers/table_sessions.rs` (`reopen`), `app/be/src/routes/web.rs`, test `app/be/tests/reopen_session.rs`.
- Quyết định: 409 `session_not_closed` / `reopen_window_expired` / `table_has_open_session` (BR-15); `items_total` reset 0; món đã hủy do force không khôi phục.
- Wiki nên cập nhật: trang API phiên bàn / nghiệp vụ phiên bàn (S-07, S-08).

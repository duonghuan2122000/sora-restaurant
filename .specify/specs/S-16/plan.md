# Plan S-16
- `app/be/src/http/handlers/table_sessions.rs`: thêm `move_table` (transaction, khóa phiên + bàn đích FOR UPDATE, ghi audit `session.move`).
- `app/be/src/routes/web.rs`: `POST /branches/{branch}/sessions/{id}/move` trong nhóm SERVICE.
- Quyết định: bàn khác chi nhánh/không tồn tại/đang tắt/thiếu body → 422 trường `table_id`; phiên đóng → 409 `session_closed`; bàn đích có phiên mở (kể cả chính bàn hiện tại) → 409 `table_has_open_session` (BR-15).

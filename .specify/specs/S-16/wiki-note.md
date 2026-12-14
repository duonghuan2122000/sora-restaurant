# Wiki note S-16
Đã làm: API chuyển bàn `POST /api/branches/{branch}/sessions/{id}/move`, body `{"table_id": N}`, quyền Owner/Manager/Staff đúng chi nhánh. Trả `SessionRow` {id,table_name,status,opened_at,closed_at,items_total}.
Lỗi: 422 `table_id` (thiếu, khác chi nhánh, bàn tắt); 409 `session_closed`; 409 `table_has_open_session`; 404 phiên không có; 403 sai chi nhánh.
Code: handlers/table_sessions.rs (`move_table`), routes/web.rs, tests/move_session.rs. Audit `session.move` before/after table_id.
Wiki nên cập nhật: trang nghiệp vụ thao tác bàn/sơ đồ bàn, lộ trình S-16 ✅. RT-07 cần phát sự kiện chuyển bàn (chưa làm).

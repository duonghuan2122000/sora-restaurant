# Wiki note S-18
Đã làm: API gộp bàn `POST /api/branches/{branch}/sessions/{id}/merge` (id = phiên đích), body `{"source_session_id": N}`, quyền Owner/Manager/Staff đúng chi nhánh. Trả `SessionRow` phiên đích.
Lỗi: 422 `source_session_id` (thiếu, trùng đích, không thuộc chi nhánh); 409 `session_closed`; 404 phiên đích không có; 403 sai chi nhánh.
Cơ chế: bảng mới `session_tables(session_id, table_id)` lưu bàn phụ; món/lượt/yêu cầu gọi của phiên nguồn chuyển sang đích, phiên nguồn đóng (items_total 0, không tính doanh thu đôi). Quét QR (`customer_sessions.rs`) và sơ đồ bàn (`table_map.rs`) nhận bàn phụ. Audit `session.merge`.
Code: handlers/table_sessions.rs (`merge`), migration 2026_12_14_000001, routes/web.rs, tests/merge_sessions.rs.
Rủi ro: mở lại (S-08) phiên nguồn đã gộp chưa bị chặn. RT-07 cần phát sự kiện gộp bàn. Wiki: trang thao tác bàn/sơ đồ bàn, lộ trình S-18.

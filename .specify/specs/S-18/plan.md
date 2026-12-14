# Plan S-18
- Migration `session_tables(session_id, table_id)`: các bàn phụ gộp vào phiên (bàn chính vẫn là `table_sessions.table_id`).
- `POST /branches/{branch}/sessions/{id}/merge`, body `{"source_session_id": N}` (id = phiên đích). Handler `merge` trong table_sessions.rs: khóa cả hai phiên theo thứ tự id tăng (tránh deadlock), kiểm cùng chi nhánh + cùng `open`, chuyển `order_batches`/`service_requests` sang đích, link bàn nguồn (và các bàn phụ của nguồn) vào `session_tables`, đóng phiên nguồn (items_total = 0 vì món đã sang đích, tránh tính doanh thu hai lần), audit `session.merge`.
- Sửa `customer_sessions::open_session_for_update` và `table_map::index` để nhận bàn phụ.
- Rủi ro: mở lại (S-08) phiên nguồn đã gộp không bị chặn; ghi nhận, ngoài phạm vi.

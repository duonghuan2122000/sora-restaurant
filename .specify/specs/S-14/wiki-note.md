# S-14 — Mở bàn thủ công (wiki-note)

**Đã làm**: nhân viên mở phiên cho bàn trống mà khách chưa quét QR. Chế độ gọn (không có spec/plan/tasks riêng).

**API**: `POST /branches/{branch}/tables/{table}/open-session` (staff/manager/owner đúng chi nhánh; không body).
- 201 `SessionRow` `{id, table_name, status:'open', opened_at, closed_at:null, items_total:0}`.
- 404 bàn không thuộc chi nhánh; 409 `table_inactive`; 409 `table_has_open_session` (BR-15, tính cả bàn đã gộp vào phiên khác qua `session_tables`); 403 chi nhánh khác.
- Khóa `tables ... FOR UPDATE` trong transaction; audit `session.open` (`after: {table_id, source:"staff"}`).

**Code chính**: `app/be/src/http/handlers/table_sessions.rs` (`open`), dùng lại `customer_sessions::create_session` (nay `pub(crate)`); route ở `routes/web.rs`; test `app/be/tests/open_session.rs`.
FE: `lib/tableMove.ts` (`openSession`), nút "Mở bàn" (`data-testid=open-btn`) trên bàn trống ở `views/admin/TableMapView.vue`; test trong `__tests__/table-move.spec.ts`.

**Quyết định**: không thêm cột `opened_by` (audit đủ); mở bàn đã có khách trả 409 chứ không idempotent; khách quét QR sau đó sẽ vào chung phiên đã mở.

**Wiki nên cập nhật**: trang nghiệp vụ phiên bàn/sơ đồ bàn (thêm API mở bàn), lộ trình tick S-14.

# S-07 API đóng bàn — ghi chú wiki
- Làm: `GET /branches/{b}/sessions` (phiên mở + đóng <10 phút) và `POST /branches/{b}/sessions/{id}/close` (Owner/Manager/Staff, đúng chi nhánh).
- Code: `app/be/src/http/handlers/table_sessions.rs`, route `app/be/src/routes/web.rs`, test `app/be/tests/close_session.rs` (4 test, pass trên MySQL cục bộ).
- Quy tắc: còn món `pending`/`cooking` → 409 `session_has_pending_items`; `?force=true` vẫn đóng và hủy các món đó (ghi `forced_items` trong nhật ký).
- Đóng: `status=closed`, `closed_at`, `closed_by`, `items_total` = tổng `line_total` món `served`; ghi `audit_logs` action `session.close`.
- Phiên đã đóng → 409 `session_closed`. Khóa `FOR UPDATE` chống đóng đồng thời.
- Wiki nên cập nhật: nghiep-vu (bàn/phiên), cong-nghe (API), lo-trinh (S-07 ✅). Ngoài hợp đồng FE: thêm tham số `force`.

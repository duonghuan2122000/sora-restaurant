# S-08 — API mở lại phiên trong 10 phút

**Mã PBI**: S-08
**Hạng mục lộ trình**: S-08 (BE, 2 giờ, phụ thuộc S-07)

`POST /branches/{b}/sessions/{id}/reopen`: chỉ Manager/Owner (đúng chi nhánh), ghi nhật ký `session.reopen`.
- Phiên `closed` và `closed_at` trong 10 phút → `open`, xóa `closed_at/closed_by`, `items_total = 0` (tính lại khi đóng).
- 409: `session_not_closed`, `reopen_window_expired` (hợp đồng FE S-09), `table_has_open_session` (BR-15).
- Ngoài phạm vi: khôi phục món đã hủy do đóng `force`.

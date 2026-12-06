# Kế hoạch triển khai: D-06 — API đổi QR (thu hồi token)

## File thêm/sửa

- `app/be/src/http/handlers/tables.rs`: thêm handler `rotate_qr` (POST), dùng `rules::new_token()` sẵn có, cập nhật `qr_token` của bàn, không đổi trường khác; ghi `audit::record` với action `table.rotate_qr` (không `before`/`after` chứa token — chỉ `entity_id`, `user`, `branch`, theo giả định trong spec).
- `app/be/src/routes/web.rs`: thêm route `route.post("/branches/{branch}/tables/{id}/rotate-qr", tables::rotate_qr)` trong cùng group `require_roles(MANAGEMENT)` + `require_branch` đang bọc các route bàn D-03 (dòng ~90-95) — tái dùng kiểm quyền có sẵn, không viết middleware mới.
- `app/be/tests/tables.rs`: thêm test cho rotate QR (Manager đúng chi nhánh thành công + token đổi + có nhật ký; Manager chi nhánh khác bị 403/404 theo hành vi `require_branch` hiện tại; bàn không tồn tại → 404).

## Quyết định kỹ thuật chính

- Tái dùng `rules::new_token()` (D-03) — không viết sinh token mới; lặp tối đa 3 lần nếu trùng unique index, giống mẫu ở `store`.
- Trả về `Table` đầy đủ (gồm `qr_token` mới) giống response của `show`/`update`, để nhân viên dùng ngay cho bước in lại QR (D-07 sau này).
- Không đổi `table_sessions` đang mở — không nằm trong phạm vi (xem Giả định trong spec.md).
- Action nhật ký mới: `table.rotate_qr`, entity `table` — theo đúng pattern `AuditEntry` đã có trong `tables.rs`.

## Rủi ro / BR liên quan

- BR-04 (chụp QR về nhà gọi bậy) và BR-15 (QR chi nhánh A dùng ở B) — xác nhận hành vi đổi token làm mất hiệu lực token cũ ngay (không có cơ chế cache/token dự phòng nào khác cần dọn).
- Quyền: phải dùng đúng `require_roles(MANAGEMENT)` + `require_branch` để Manager chi nhánh khác không đổi được QR bàn ngoài phạm vi — không viết kiểm tra quyền riêng trong handler.

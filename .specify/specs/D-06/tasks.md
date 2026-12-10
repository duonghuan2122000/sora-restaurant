# Tasks: D-06 — API đổi QR (thu hồi token)

- [X] T001 Thêm handler `rotate_qr` trong `app/be/src/http/handlers/tables.rs`: sinh token mới bằng `rules::new_token()` (thử lại tối đa 3 lần nếu trùng), `UPDATE tables SET qr_token WHERE id = branch`, trả lỗi 404 nếu bàn không thuộc chi nhánh, ghi `audit::record` action `table.rotate_qr` (user, branch, entity_id, không before/after chứa token).
- [X] T002 Thêm route `POST /branches/{branch}/tables/{id}/rotate-qr` trong `app/be/src/routes/web.rs`, trong cùng group `require_roles(MANAGEMENT)` + `require_branch` đang bọc các route bàn (D-03).
- [X] T003 [P] Viết test trong `app/be/tests/tables.rs`: Manager đúng chi nhánh gọi rotate-qr → 200, `qr_token` khác token cũ, response trả về bàn đầy đủ.
- [X] T004 [P] Viết test trong `app/be/tests/tables.rs`: sau khi rotate, token cũ không còn gắn với bàn (query DB hoặc gọi lại API với token cũ nếu có endpoint liên quan — tối thiểu assert token DB đã đổi và khác giá trị cũ).
- [X] T005 [P] Viết test trong `app/be/tests/tables.rs`: Manager của chi nhánh khác gọi rotate-qr cho bàn không thuộc chi nhánh được giao → bị từ chối (403/404 theo hành vi `require_branch` hiện tại); bàn không tồn tại trong chi nhánh → 404.
- [X] T006 Viết test trong `app/be/tests/audit_logs.rs` hoặc `app/be/tests/tables.rs`: sau khi rotate-qr thành công có đúng 1 dòng `audit_logs` với `action = 'table.rotate_qr'`, `entity = 'table'`, đúng `user_id`, `branch_id`, `entity_id`.
- [X] T007 Chạy `cd app/be && cargo fmt --check && cargo clippy --all-targets -- -D warnings && cargo test tables` và `cargo test audit_logs`; ghi log tóm tắt (số test qua) ra `.specify/specs/D-06/evidence/test-output.txt` (đã dọn) làm bằng chứng.

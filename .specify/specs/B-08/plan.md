# Kế hoạch triển khai: B-08 — API tạm đóng / mở lại chi nhánh

## File sẽ thêm/sửa

- `app/be/src/services/branches.rs`: thêm hàm `ensure_can_pause` / `ensure_can_reopen` (kiểm trạng thái hiện tại + còn phiên mở), tách để test đơn vị không cần DB thật cho phần logic trạng thái, phần đếm phiên mở query trực tiếp trong handler (giống pattern `ensure_deletable` ở `services/areas.rs`).
- `app/be/src/http/handlers/branches.rs`: thêm hai handler `pause`, `reopen` — đọc trạng thái hiện tại, kiểm điều kiện, `UPDATE branches SET status = ... WHERE id = {id}`, ghi `audit::record` (`branch.pause` / `branch.reopen`), trả `Json<Branch>`.
- `app/be/src/routes/web.rs`: thêm 2 route trong nhóm `require_roles(OWNER)` + `require_branch` đã có cho B-07 (`/branches/{branch}/settings`):
  - `POST /branches/{branch}/pause`
  - `POST /branches/{branch}/reopen`
- `app/be/tests/branches_pause.rs` (mới): test feature theo pattern `tests/branch_settings.rs`.

## Quyết định kỹ thuật chính

- Không thêm migration/cột mới — dùng lại `branches.status` (`active`/`paused`/`closed`) đã có từ N-08.
- Điều kiện chặn BR-16: đếm `table_sessions` có `branch_id = {id} AND status = 'open'`; có ≥ 1 dòng → 409 `conflict` trước khi kiểm trạng thái chi nhánh, để thông báo đúng lý do (còn phiên mở) ưu tiên hơn thông báo "đã paused".
- Thứ tự kiểm ở `pause`: (1) chi nhánh phải `active` (không thì 409 "đã tạm đóng hoặc đã đóng vĩnh viễn"), (2) không còn phiên `open` (409 BR-16). Ở `reopen`: chi nhánh phải `paused` (không thì 409).
- Dùng `ApiError::conflict(message)` có sẵn trong `http/error.rs`, không cần mã lỗi riêng (giống `branch.settings.update` không cần mã riêng ngoài `conflict`).
- Quyền: chỉ Owner (`require_roles(OWNER)` + `require_branch`), giống nhóm route B-06/B-07 — không mở cho Manager.
- Audit: dùng `AuditEntry::new("branch.pause", "branch")` / `"branch.reopen"`, `.before(json!(before))`, `.after(json!(after))` như các handler khác trong file.

## Rủi ro / BR liên quan

- BR-16 (chặn tạm đóng khi còn phiên mở) là yêu cầu nghiệp vụ chính, đã có kịch bản test riêng.
- `status = closed` chưa có API nào tạo ra (không có migration mặc định, không seed) — chỉ cần đảm bảo logic không coi `closed` là hợp lệ để pause/reopen; test có thể set trực tiếp qua `UPDATE` trong helper test.

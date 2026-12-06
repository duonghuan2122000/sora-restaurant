# Ghi chú cho wiki — B-08: API tạm đóng / mở lại chi nhánh

- Đã làm: thêm 2 API Owner-only `POST /branches/{branch}/pause` và `POST /branches/{branch}/reopen`, dùng lại cột `branches.status` (active/paused/closed) đã có từ N-08, không thêm migration.
- File code chính:
  - `app/be/src/http/handlers/branches.rs` — hàm `pause`, `reopen`, `has_open_table_sessions`.
  - `app/be/src/routes/web.rs` — 2 route mới, nhóm `require_roles(OWNER)` + `require_branch`, cạnh route `/branches/{branch}/settings` (B-07).
  - `app/be/tests/branches_pause.rs` — test feature (4 test, pattern giống `tests/branch_settings.rs`).
- Quy tắc nghiệp vụ mới/áp dụng:
  - BR-16: tạm đóng (`pause`) bị chặn 409 khi còn `table_sessions` nào `status = 'open'` của chi nhánh đó.
  - `pause` chỉ hợp lệ khi chi nhánh đang `active`; `reopen` chỉ hợp lệ khi đang `paused`. Chi nhánh `closed` (đóng vĩnh viễn) không áp dụng cho cả hai API — coi như ngoài phạm vi vận hành tạm đóng/mở lại.
  - Mỗi lần đổi trạng thái thành công ghi `audit_logs` với action `branch.pause` / `branch.reopen` (trước/sau).
  - Việc chặn khách quét QR khi `branch.status != "active"` đã có từ trước (F-02), không cần sửa gì thêm — chi nhánh `paused` tự động bị chặn nhận khách mới.
- Trang wiki nên cập nhật: trang nghiệp vụ/API về chi nhánh (B-03/B-06/B-07) — thêm mục trạng thái vận hành `active/paused/closed` và hai API mới; trang về BR-16 (nếu có trang riêng liệt kê business rules) nên dẫn tới B-08 là nơi thực thi.
- Hạng mục kế tiếp phụ thuộc B-08: `B-09` (nút tạm đóng + trang QR "tạm nghỉ" cho khách, FE, phụ thuộc B-08 + F-03).

# Ghi chú wiki: S-05 — API hủy món

- **Đã làm**: thêm `POST /branches/{branch}/order-items/{id}/cancel` (nhóm quyền `SERVICE` + `require_branch`: Owner/Manager/Staff; Kitchen bị 403).
  - Body tùy chọn `{"reason"?: string}` (trim; rỗng = không lý do; tối đa 500 ký tự).
  - Món `pending`: Owner/Manager/Staff hủy được, lý do không bắt buộc.
  - Món `cooking`: chỉ Owner/Manager (Staff → 403 `forbidden`), bắt buộc lý do (thiếu/rỗng → 422 `errors.reason`).
  - Món `ready`/`served`/`cancelled` → 409 `item_not_cancellable`; phiên đã đóng → 409 `session_closed`; món chi nhánh khác/không tồn tại → 404 `not_found`.
  - Thành công: `status='cancelled'`, lưu `cancel_reason`, `cancelled_by`, `cancelled_at`; trả `{id, status, cancel_reason, cancelled_by}`; ghi nhật ký `order_item.cancel` (entity `order_item`, before `{status, qty, line_total, batch_id}`, after `{status, cancel_reason}`).
- **File code chính**:
  - `app/be/src/http/handlers/service_batches.rs` (`ItemParam`, `Cancelled`, `cancel`).
  - `app/be/src/routes/web.rs` (route trong nhóm SERVICE + `require_branch`).
  - `app/be/tests/service_batches.rs` (5 test S-05 mới, tổng 10 test file).
- **Quyết định/quy tắc mới**: lý do tự do (không giới hạn danh sách cố định; S-06 tự gợi ý các lựa chọn BR-09); hủy ở cấp từng dòng món, không có API hủy cả lượt; món `ready`/`served` không hủy được qua API này; không cần migration (cột đã có từ H-01). Không đổi `docs/`.
- **Trang wiki nên cập nhật**: `wiki/nghiep-vu/xu-ly-don-va-kds.md` (luồng hủy món), `wiki/nghiep-vu/quy-tac-nghiep-vu.md` (BR-09), `wiki/lo-trinh/trang-thai-code.md` (S-05 ✅), trang API/route làn S nếu có.

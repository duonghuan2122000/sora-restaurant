# Nghiên cứu kỹ thuật: Nhân viên xử lý yêu cầu (G-03)

**Mã PBI**: G-03
**Liên kết spec**: .specify/specs/G-03/spec.md

## Câu hỏi & quyết định

### 1. Hợp đồng API cho nhân viên

- **Quyết định**: Ba route trong nhóm `SERVICE` + `require_branch`:
  - `GET /branches/{branch}/service-requests` — danh sách yêu cầu đang mở (`pending`, `acknowledged`) của phiên `open` thuộc chi nhánh, cũ nhất trước.
  - `POST /branches/{branch}/service-requests/{id}/acknowledge` — `pending` → `acknowledged`, ghi `handled_by`, `handled_at`.
  - `POST /branches/{branch}/service-requests/{id}/resolve` — `pending`/`acknowledged` → `resolved`, ghi `handled_by`, `handled_at`.
- **Lý do**: Cùng pattern action endpoint của S-01 (`order-batches/{id}/confirm`) và S-10 (`order-items/{id}/serve`), dễ test và thông báo lỗi riêng.
- **Phương án khác**: Một route `PATCH /branches/{branch}/service-requests/{id}` với body `{status}` — không chọn vì ít rõ ràng về luật chuyển trạng thái.

### 2. Cập nhật trạng thái + ghi người xử lý an toàn đồng thời

- **Quyết định**: Trong `db::transaction`, `SELECT r.status, s.status AS session_status ... FOR UPDATE` trên `service_requests JOIN table_sessions WHERE r.id = {id} AND s.branch_id = {branch}`; kiểm tra trạng thái rồi `UPDATE service_requests SET status = {new}, handled_by = {user.id}, handled_at = NOW(), updated_at = NOW() WHERE id = {id}`.
- **Lý do**: Khóa dòng đảm bảo 2 nhân viên bấm đồng thời chỉ một người thắng; người thua thấy trạng thái mới và nhận 409, không ghi đè `handled_by`.
- **Phương án khác**: `UPDATE ... WHERE id = {id} AND status = 'pending'` rồi kiểm tra `affected_rows` — không chọn vì cần thêm query để phân biệt 404 / 409 / lỗi phiên đóng.

### 3. Danh sách: lọc theo phiên đang mở & chi nhánh

- **Quyết định**: `JOIN table_sessions s ON s.id = r.session_id JOIN tables t ON t.id = s.table_id LEFT JOIN users u ON u.id = r.handled_by WHERE s.branch_id = {branch} AND s.status = 'open' AND r.status IN ('pending','acknowledged') ORDER BY r.created_at, r.id`.
- **Lý do**: Khớp `table_map.rs` (cùng cách join `tables`) và `service_batches::pending`; trả kèm `table_name`, `handled_by_name`.
- **Phương án khác**: Lọc theo `r.status <> 'resolved' AND <> 'cancelled'` — tương đương nhưng tường minh hơn với hai trạng thái đang mở.

### 4. Nhấp nháy trên sơ đồ bàn

- **Quyết định**: Giữ nguyên truy vấn `table_map.rs` (`calls` đếm `status = 'pending'`), thêm keyframes CSS nhấp nháy cho `.sora-map__table--call` và thêm polling 10 giây vào `TableMapView.vue`/`ServiceRequestsView.vue`.
- **Lý do**: "Tiếp nhận" chuyển yêu cầu khỏi `pending` → bàn thôi nhấp nháy, đúng giả định spec; không phá hợp đồng S-12 đã test.
- **Phương án khác**: Dùng Echo/Reverb — thuộc RT-11, ngoài phạm vi hạng mục.

### 5. Trạng thái lỗi

- **Quyết định**: `404 not_found` (không có yêu cầu thuộc chi nhánh), `409 session_closed` (phiên đã đóng), `409 request_not_pending` (tiếp nhận yêu cầu không còn `pending`), `409 request_resolved` (xử lý xong yêu cầu đã `resolved`/`cancelled`).
- **Lý do**: Khớp cách đặt mã lỗi `snake_case` đang dùng (`batch_not_pending`, `session_closed`).
- **Phương án khác**: Gộp mọi xung đột thành `request_not_open` — không chọn vì FE muốn thông báo cụ thể hơn.

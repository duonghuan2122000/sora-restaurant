# Nghiên cứu: D-01 Khu vực

## Quyết định 1 — Vị trí route
- **Quyết định**: `/branches/{branch}/areas...` trong nhóm `web` (`src/routes/web.rs`), middleware `require_roles(MANAGEMENT)` + `require_branch`.
- **Lý do**: có sẵn `{branch}` trên đường dẫn nên `require_branch` (A-05) tự kiểm quyền (Manager chi nhánh khác → 403, Owner chi nhánh không tồn tại → 404); cùng mẫu với `GET /branches/{branch}`.
- **Khác**: `/areas?branch_id=` (phải tự kiểm trong handler, dễ sót).

## Quyết định 2 — Thứ tự
- **Quyết định**: cột `sort` (int unsigned). Thêm mới = MAX(sort)+1 theo chi nhánh. Sắp xếp lại bằng `POST /branches/{branch}/areas/reorder` nhận `{ "ids": [...] }` phải đúng bằng tập khu vực hiện có; ghi `sort` = 1..n.
- **Lý do**: `POST` tránh va chạm route `PUT /areas/{id}`; gửi cả danh sách tránh lệch thứ tự khi sửa từng phần.
- **Khác**: gửi `sort` từng khu vực (dễ trùng/lệch); kéo-thả từng bước (nhiều request).

## Quyết định 3 — Trùng tên
- **Quyết định**: cột `name_key` (= chữ thường của tên) + unique index `(branch_id, name_key)` để chặn race (SC-004); ứng dụng kiểm trước để báo 422 theo trường, nếu unique vẫn chặn (race) thì cũng trả 422 như `branches::store`.
- **Lý do**: xóa cứng nên unique không vướng xóa mềm (khác `categories`).
- **Khác**: chỉ kiểm ở ứng dụng (race).

## Quyết định 4 — Xóa
- **Quyết định**: xóa cứng; còn bàn → 409 `area_not_empty`. Bảng `tables` chưa có (D-03) nên hàm đếm bàn tạm trả 0, cùng cách `categories::count_items`; D-03 nối thật.
- **Lý do**: giữ phạm vi dưới 4 giờ, không tạo bảng ngoài hạng mục.
- `branch_id` FK → `branches`, `on delete cascade`.

## Quyết định 5 — Nhật ký
- `audit::record` với action `area.create|update|reorder|delete`, entity `area`, kèm `branch_id`.

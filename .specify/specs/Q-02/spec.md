# Q-02 — Xem lịch sử giá của món

**Mã PBI**: Q-02
**Hạng mục lộ trình**: Q-02 (FE, 2 giờ, phụ thuộc Q-01 (hđ))

Owner bấm "Lịch sử giá" ở dòng món trong `/admin/menu/items` để xem các lần đổi giá (giá chung và giá chi nhánh), mới nhất trước: thời điểm, người sửa, phạm vi, giá cũ → mới. Có trạng thái đang tải, rỗng, lỗi + thử lại.

Hợp đồng API giả định (BE chưa có, Q-01 chỉ ghi dữ liệu): `GET /api/menu-items/{id}/price-history` → `{ items: [{id, branch_id|null, branch_name|null, old_price, new_price, changed_by, changed_at}] }`.

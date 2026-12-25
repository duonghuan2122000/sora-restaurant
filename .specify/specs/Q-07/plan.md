# Kế hoạch kỹ thuật: Q-07 — API đọc lịch sử giá của món

**Mã PBI**: Q-07 (chế độ gọn: plan + tasks viết một lượt, không chạy `/sora-plan`/`/sora-task` riêng — 1h, 1 làn BE)

## File sẽ thêm/sửa

- `app/be/src/http/handlers/pricing.rs` — thêm hàm `history(Params(id): Params<i64>) -> laravel::Result<Json<PriceHistoryList>>`.
- `app/be/src/routes/web.rs` — thêm route `GET /menu-items/{id}/price-history` trong nhóm `require_roles(MANAGEMENT)` (khớp FR-001: Owner + Manager, không giới hạn chi nhánh).
- `app/be/tests/pricing.rs` (file test mới hoặc thêm vào file test pricing hiện có nếu đã tồn tại) — các ca ở mục Test bên dưới.

## Quyết định kỹ thuật chính

- Đường dẫn route là `/menu-items/{id}/price-history` (gạch nối, không có tiền tố `/menu/`), **khớp đúng** những gì FE đã gọi sẵn từ Q-02 (`app/fe/src/lib/priceHistory.ts`) — không đổi vì sẽ phải sửa lại FE đã merge.
- Nhóm quyền: `MANAGEMENT` (Owner + Manager), không `OWNER`-only như các route menu khác — vì FR-001 yêu cầu cả hai, và lịch sử giá là dữ liệu toàn hệ thống của món, không phải dữ liệu riêng một chi nhánh nên Manager không cần giới hạn theo chi nhánh được giao (không qua `branch_scope`).
- Truy vấn: `SELECT ph.id, ph.branch_id, b.name AS branch_name, ph.old_price, ph.new_price, u.name AS changed_by, ph.changed_at FROM price_history ph LEFT JOIN branches b ON b.id = ph.branch_id JOIN users u ON u.id = ph.changed_by WHERE ph.item_id = {id} ORDER BY ph.changed_at DESC, ph.id DESC`. `LEFT JOIN branches` vì `branch_id` có thể `NULL` (giá chung); `changed_by` trả tên người dùng (`users.name`) để khớp kiểu `string` phía FE (không trả id).
- 404 khi món không tồn tại: gọi `menu_items::find(id)` trước (đã có sẵn, trả lỗi not_found đúng chuẩn) rồi mới truy vấn lịch sử — tái dùng, không viết lại logic not-found.
- Món chưa từng đổi giá: query trả mảng rỗng tự nhiên, không cần nhánh if riêng.
- Thời điểm trùng giây (sửa giá hàng loạt): `ORDER BY changed_at DESC, id DESC` giữ đúng thứ tự chèn (id tăng dần ~ thời gian chèn).

## Rủi ro / BR liên quan

- BR liên quan: mục 4.5 "Lưu lịch sử giá" (docs/nghiep-vu.md) — chỉ đọc, không ghi thêm, không đổi cách `record_price_change` (Q-01) hoạt động.
- Rủi ro duy nhất: lệch hợp đồng với FE nếu đặt sai tên trường hoặc sai đường dẫn — đối chiếu kỹ với `priceHistory.ts` trước khi viết test.

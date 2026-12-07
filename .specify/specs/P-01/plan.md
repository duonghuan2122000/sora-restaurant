# Kế hoạch triển khai: P-01 — Migration `item_approvals`, cột `approval_status`

File thêm/sửa:
- `app/be/database/migrations/2026_12_07_000001_alter_menu_items_add_approval_status.rs` — thêm cột `approval_status` (string, default `approved`) vào `menu_items`.
- `app/be/database/migrations/2026_12_07_000002_create_item_approvals_table.rs` — tạo bảng `item_approvals`: `id, item_id (FK menu_items), proposed (json/text), submitted_by (FK users), submitted_at (timestamp), decision (string, nullable), decided_by (FK users, nullable), decided_by (timestamp, nullable), reject_reason (text, nullable)` + `timestamps()`.
- `app/be/tests/item_approvals_migration.rs` — test tích hợp: migrate xong, cột/bảng tồn tại, insert/đọc được giá trị.

Quyết định kỹ thuật chính:
- Theo mẫu migration có sẵn (`2026_12_06_000050_alter_branch_item_overrides_add_sold_out.rs` cho alter, `2026_12_05_000009_create_menu_items_table.rs` cho create): dùng `tx.schema().alter(...)`/`.create(...)`, `table.foreign_id(...).references(...)`.
- Không thêm model/service/route ở hạng mục này (đúng phạm vi P-01, API thuộc P-02+); chỉ viết migration + 1 test xác nhận cấu trúc.
- `approval_status` mặc định `approved` để không ảnh hưởng món hiện có (giả định đã ghi trong spec.md).
- `item_id` và `submitted_by`/`decided_by` dùng `foreign_id(...).references(...)`; `decided_by` nullable vì chưa có quyết định khi mới gửi duyệt.
- Không tạo migration rollback riêng (dự án dùng forward-only theo skill `database-and-models`).

Rủi ro / BR liên quan:
- BR liên quan mục 4.7 `docs/nghiep-vu.md` (món riêng chi nhánh & duyệt) — chỉ migration, không validate nghiệp vụ ở đây.
- Rủi ro: tên migration phải sort đúng thứ tự thời gian sau các migration ngày 2026-12-06 hiện có — dùng tiền tố ngày 2026-12-07 để chắc chắn chạy sau `C-03`/`E-05`.
- Rủi ro: cần chạy lại toàn bộ test suite (`cargo test`) để đảm bảo không phá vỡ migration cũ do thứ tự alter trên `menu_items`.

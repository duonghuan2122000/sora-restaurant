# Tasks: P-01 — Migration `item_approvals`, cột `approval_status`

- [x] T001 Tạo migration `app/be/database/migrations/2026_12_07_000001_alter_menu_items_add_approval_status.rs` thêm cột `approval_status` (string, default `approved`) vào `menu_items`.
- [x] T002 Tạo migration `app/be/database/migrations/2026_12_07_000002_create_item_approvals_table.rs` tạo bảng `item_approvals` theo mục 8 `docs/nghiep-vu.md`.
- [x] T003 [P] Viết test tích hợp `app/be/tests/item_approvals_migration.rs`: sau migrate, insert một dòng `item_approvals` hợp lệ và đọc lại, kiểm tra `menu_items.approval_status` có giá trị mặc định đúng.
- [x] T004 Chạy `cargo fmt --check && cargo clippy --all-targets && cargo test` trong `app/be`, ghi log ra `.specify/specs/P-01/evidence/test-run.log` (đã dọn), trích dòng tổng kết làm bằng chứng.

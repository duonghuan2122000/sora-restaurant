# Kế hoạch: C-11

**Liên kết spec**: .specify/specs/C-11/spec.md

## File
- `app/be/database/migrations/2026_12_06_000003_create_item_option_groups_table.rs` (mới)
- `app/be/src/http/handlers/item_option_groups.rs` (mới: index, attach, detach, reorder)
- `app/be/src/http/handlers/option_groups.rs` (mở `pub` find_group, group_from_row, thêm `id()`)
- `app/be/src/http/handlers/mod.rs`, `app/be/src/routes/web.rs` (đăng ký, nhóm OWNER)
- `app/be/tests/item_option_groups.rs` (mới)

## Quyết định
- Bốn route nhỏ thay vì PUT đồng bộ cả danh sách; dùng lại `menu_items::check_order` cho reorder.
- Xóa mềm nhóm không xóa dòng pivot; lọc bằng `option_groups.deleted_at IS NULL` khi đọc.
- Không `branch_id` (menu chung, quyết định đã chốt).

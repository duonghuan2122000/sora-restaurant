# Danh sách Task: C-11

**Mã PBI**: C-11

- [X] T001 Migration `app/be/database/migrations/2026_12_06_000003_create_item_option_groups_table.rs`.
- [X] T002 Handler `app/be/src/http/handlers/item_option_groups.rs` (index/attach/detach/reorder + audit).
- [X] T003 Khai báo module trong `app/be/src/http/handlers/mod.rs`, route trong `app/be/src/routes/web.rs`, mở pub trong `option_groups.rs`.
- [X] T004 Feature test `app/be/tests/item_option_groups.rs`.
- [X] T005 Chạy rustfmt --check và `cargo test`; clippy không chạy được (xem wiki-note).
- [X] T006 Bằng chứng test tại `.specify/specs/C-11/evidence/` và `wiki-note.md`.

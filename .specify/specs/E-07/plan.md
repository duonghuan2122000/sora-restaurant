# Kế hoạch: E-07
- Migration `2026_12_11_000001_create_branch_option_overrides_table.rs` (unique branch_id+option_id, cascade theo chi nhánh).
- Handler `app/be/src/http/handlers/branch_option_sold_out.rs` theo mẫu `branch_item_sold_out.rs`; route trong nhóm STAFF_ANY + require_branch.
- Test `app/be/tests/branch_option_sold_out.rs`.

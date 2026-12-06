# Kế hoạch: E-03

- Migration `2026_12_06_000051_alter_branch_item_overrides_add_price.rs`: cột `price` bigint nullable (null = dùng giá chung).
- Handler `app/be/src/http/handlers/branch_item_prices.rs` (index, update, destroy), upsert theo mẫu E-05, ghi audit before/after.
- Dùng `services::menu_items::round_price` để làm tròn/kiểm giá.
- Route trong `app/be/src/routes/web.rs`, nhóm MANAGEMENT + `require_branch`, cạnh `item-overrides`.
- Rủi ro: BR-13 (đổi giá chung giữ giá riêng) tự thỏa vì giá riêng lưu cột riêng.

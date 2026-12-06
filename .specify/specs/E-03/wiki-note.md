# Ghi chú wiki: E-03
- Làm: API giá riêng theo chi nhánh. GET/PUT/DELETE `/branches/{branch}/item-prices[/{item}]`; DELETE = Trở về giá chung (price NULL).
- Code: `app/be/src/http/handlers/branch_item_prices.rs`, migration `..._000051_alter_branch_item_overrides_add_price.rs`, route trong `routes/web.rs` (nhóm MANAGEMENT + require_branch), test `tests/branch_item_prices.rs`.
- Quy tắc: giá làm tròn bằng `round_price`; audit `branch_item.price`; đổi giá chung không đụng giá riêng (BR-13).
- Test chưa chạy được (không MySQL) — cần CI xác nhận.
- Wiki nên cập nhật: làn overrides (E), trang giá hiệu lực.

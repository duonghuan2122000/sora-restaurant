# Spec: Q-05 — API sửa giá hàng loạt + xem trước

**Mã PBI**: Q-05
**Hạng mục lộ trình**: Q-05 (BE, 3 giờ, phụ thuộc Q-01)

Owner sửa giá chung của nhiều món một lần theo % hoặc số tiền, trong phạm vi tất cả / một danh mục / danh sách món; xem trước trước khi áp dụng.

- `POST /menu/items/bulk-price` (chỉ Owner) body `{mode: percent|amount, value, scope: all|category|items, category_id?, item_ids?, apply?}`.
- `apply` mặc định false = chỉ xem trước, không ghi. Trả `{applied, changes[{item_id,name,old_price,new_price,kept_branches}], skipped[{item_id,name,reason}]}`.
- Giá mới làm tròn nửa lên theo `PRICE_STEP` (1.000 đ). Giá riêng chi nhánh được giữ nguyên (BR-13).
- Món có giá mới âm/không hợp lệ hoặc không nhỏ hơn giá gốc bị bỏ qua (`skipped`), không làm hỏng cả lô.
- Áp dụng ghi `price_history` từng món và nhật ký `menu_item.bulk_price`.
- 422: mode/value/scope sai, số tiền không nguyên.

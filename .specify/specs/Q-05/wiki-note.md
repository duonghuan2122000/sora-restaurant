# Wiki note — Q-05
**Đã làm**: API BE sửa giá chung hàng loạt kèm xem trước. Chưa có FE (Q-06).
**File chính**: `app/be/src/http/handlers/pricing.rs` (`bulk`), route `POST /menu/items/bulk-price` (Owner) trong `routes/web.rs`, test `app/be/tests/bulk_price.rs`.
**Quy tắc**:
- Body `{mode: percent|amount, value, scope: all|category|items, category_id?, item_ids?, apply?}`; `apply` mặc định false = xem trước.
- Giá mới làm tròn nửa lên tới PRICE_STEP (1.000 đ, chưa cấu hình được). Giá riêng chi nhánh được giữ (BR-13), response báo `kept_branches`.
- Món có giá mới âm hoặc không nhỏ hơn giá gốc vào `skipped`.
- Ghi `price_history` từng món + audit `menu_item.bulk_price`.
**Wiki nên cập nhật**: trang giá chung/giá chi nhánh (BR-13), API menu, lộ trình làn Q.

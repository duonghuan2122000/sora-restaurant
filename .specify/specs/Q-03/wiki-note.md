# Wiki note — Q-03

**Đã làm**: API BE cho BR-13. Owner đổi giá chung của món và chọn giữ hoặc đè giá riêng của các chi nhánh. Chưa có FE (Q-04 làm màn xác nhận).

**File code chính**:
- `app/be/src/http/handlers/pricing.rs` — `overrides` (GET) và `update_base` (PUT).
- `app/be/src/routes/web.rs` — 2 route mới trong nhóm Owner: `GET /menu/items/{id}/price-overrides`, `PUT /menu/items/{id}/base-price`.
- `app/be/tests/base_price.rs` — test.

**Quyết định/quy tắc mới**:
- `PUT /menu/items/{id}/base-price` nhận `{price, override_branches?}`. Mặc định `false` = giữ giá riêng; trả `{item, kept_branches, overridden_branches}`.
- Đè giá riêng = đặt `branch_item_overrides.price = NULL` (chi nhánh theo giá chung mới), giữ các cột override khác. Ghi `price_history` cho giá chung và cho từng chi nhánh bị đè.
- Endpoint riêng, không đổi `PUT /menu/items/{id}`. GET preview cho màn xác nhận Q-04 gọi trước khi lưu.

**Trang wiki nên cập nhật**: trang nghiệp vụ giá chung/giá chi nhánh (BR-13), trang API menu, lộ trình làn Q (Q-03 xong).

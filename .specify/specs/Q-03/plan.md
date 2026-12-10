# Kế hoạch: Q-03 (chế độ gọn, chỉ BE)

- Thêm `app/be/src/http/handlers/pricing.rs` (module mới của làn Q): `overrides` (GET) và `update_base` (PUT).
- Đăng ký trong `app/be/src/http/handlers/mod.rs` và `app/be/src/routes/web.rs` (nhóm OWNER + `bump_menu_cache`, cạnh route `/menu/items/{id}/...`).
- Tái dùng `rules::round_price`, `rules::record_price_change` (Q-01), `audit::record`, `menu_items::find`.
- "Đè giá riêng" = đặt `branch_item_overrides.price = NULL` (như "Trở về giá chung" E-03), giữ các cột override khác.
- Quyết định: endpoint riêng thay vì thêm tham số vào `PUT /menu/items/{id}` để không đổi hợp đồng cũ; GET preview tách riêng để Q-04 hiển thị trước khi xác nhận.
- Rủi ro: BR-13; hai request đồng thời — chỉ ghi lịch sử cho dòng thực sự bị đổi.
- Test: `app/be/tests/base_price.rs`.

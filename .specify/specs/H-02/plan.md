# Kế hoạch: H-02
- `app/be/src/services/cart.rs`: `price_cart(branch_id, lines, now_min) -> Quote` (lỗi từng dòng, tổng các dòng hợp lệ), `in_window` hỗ trợ qua nửa đêm.
- `effective_menu.rs`: thêm `window` (time_from/time_to của món) vào `EffectiveItem`.
- Test: `tests/cart_pricing.rs` + unit test `in_window`.
- Quyết định: là hàm service, chưa có endpoint; chưa xét khung giờ danh mục; thứ tự kiểm tra: không còn bán, hết món, khung giờ, tùy chọn, đổi giá.

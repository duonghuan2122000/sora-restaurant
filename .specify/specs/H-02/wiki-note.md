# H-02 — ghi chú wiki
- Đã làm: `services/cart.rs::price_cart` kiểm tra và định giá giỏ, lỗi theo dòng (`LineError`: Unavailable, SoldOut, PriceChanged, OutsideWindow, InvalidOption, InvalidQty).
- Code chính: app/be/src/services/cart.rs, effective_menu.rs (thêm `window`), tests/cart_pricing.rs.
- Quy tắc: đơn giá = giá hiệu lực + phụ thu tùy chọn; PriceChanged so với giá chưa gồm tùy chọn; tùy chọn hết hàng hoặc sai min/max nhóm là InvalidOption; qty 1..=99.
- Chưa làm: khung giờ danh mục; endpoint gửi đơn (H-03 dùng hàm này).
- Trang wiki nên cập nhật: nghiệp vụ gọi món/giỏ hàng, cong-nghe BE services, lộ trình H-02.

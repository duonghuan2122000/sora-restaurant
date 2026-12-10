# Đặc tả: Màn xác nhận đổi giá chung (BR-13)

**Mã PBI**: Q-04
**Hạng mục lộ trình**: Q-04

Owner sửa món và đổi giá: nếu có chi nhánh giữ giá riêng, hiện màn xác nhận liệt kê chi nhánh + giá riêng, mặc định giữ; tích ô để đè. Dùng GET price-overrides và PUT base-price (Q-03). Không có giá riêng thì lưu thẳng.

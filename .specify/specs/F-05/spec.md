# Đặc tả: F-05

**Mã PBI**: F-05
**Hạng mục lộ trình**: F-05
**Trạng thái**: Hoàn thành

Đầu trang menu khách (nghiệp vụ mục 3.2): logo thương hiệu, tên chi nhánh, số bàn, giờ mở cửa, thông báo/ghi chú. Ngoài giờ mở cửa hiện rõ và kèm giờ mở lại (nút gọi món khóa thuộc hạng mục khác). Dùng dữ liệu giả (F-04) cho phần chưa có API.

- FR-001: Component hiện logo (ảnh hoặc biểu tượng dự phòng), chi nhánh, "Bàn N".
- FR-002: Hiện giờ mở cửa hôm nay; `null` = "Mở cả ngày"; ngoài giờ = cảnh báo + giờ mở lại.
- FR-003: Thông báo chỉ hiện khi có.

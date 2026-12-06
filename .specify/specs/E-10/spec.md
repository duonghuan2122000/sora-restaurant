# Đặc tả: E-10

**Mã PBI**: E-10
**Hạng mục lộ trình**: E-10

Truy vấn menu hiệu lực của chi nhánh (BE, service): giá = `COALESCE(override.price, price)`; bỏ món tắt bán (`enabled=0`), ẩn (`hidden`), xóa mềm, danh mục ẩn; món `sold_out` (chung hoặc ghi đè) vẫn trả kèm cờ `sold_out`; món riêng chi nhánh khác không xuất hiện. Không lọc khung giờ (tầng khách làm).

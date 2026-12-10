# Đặc tả tính năng: Màn top món

**Mã PBI**: R-05
**Hạng mục lộ trình**: R-05
**Trạng thái**: Hoàn thành (FE)

## Mô tả
Owner/Manager xem top món bán chạy hoặc bán ế của chi nhánh đang chọn tại `/admin/reports/top-items`, lọc theo khoảng ngày, danh mục, khung giờ, tiêu chí (số lượng/doanh thu). Dùng hợp đồng API R-04 (`GET /branches/{branch}/reports/top-items`).

## Kịch bản chấp nhận
1. Chưa chọn chi nhánh → nhắc chọn, không gọi API.
2. Hiện bảng món (tên, số lượng, doanh thu) theo thứ tự API trả.
3. Đổi sắp xếp bán ế / tiêu chí / danh mục / khung giờ → gọi lại API đúng tham số.
4. Khung giờ sai (từ >= đến) hoặc ngày sai → báo lỗi cục bộ, không gọi API.
5. Lỗi API → hiện thông báo, nút thử lại.

## Quyết định tự chọn
- Không lấy được danh mục thì ẩn bộ lọc danh mục (không chặn màn).
- Route con `/admin/reports/top-items` (managementOnly) kèm mục nav "Top món".

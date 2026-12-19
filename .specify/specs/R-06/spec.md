# Đặc tả tính năng: Báo cáo hủy món

**Mã PBI**: R-06
**Hạng mục lộ trình**: R-06
**Trạng thái**: Hoàn thành

## Mô tả
Owner/Manager xem các món đã hủy của chi nhánh đang chọn: ai hủy, chi nhánh, lúc nào, lý do, giá trị (nghiệp vụ mục 9, BR-09).

## Kịch bản chấp nhận
1. Lọc khoảng ngày (theo ngày hủy, giờ VN, mặc định 7 ngày, tối đa 92) → danh sách mới nhất trước, kèm tổng lượt/phần/giá trị của cả khoảng.
2. Khách tự hủy hiện "Khách"; món bị hủy khi đóng bàn hiện người đóng và lý do "Đóng bàn".
3. Manager chỉ chi nhánh được giao; Phục vụ/Bếp bị từ chối.

## Quyết định tự chọn
- Theo từng chi nhánh như các báo cáo khác; tổng hợp toàn chuỗi thuộc R-09.
- Gồm món hủy của mọi phiên (cả đang mở), khác doanh thu chỉ tính phiên đã đóng.
- Sửa đóng bàn (force) để ghi người hủy, lúc hủy, lý do "Đóng bàn"; dữ liệu cũ lấy `updated_at`, người hủy "Không rõ".
- Phân trang 50 dòng; không lọc theo người/lý do, không xuất CSV.

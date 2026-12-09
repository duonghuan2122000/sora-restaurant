# Đặc tả tính năng: Màn doanh thu theo ngày

**Mã PBI**: R-02
**Hạng mục lộ trình**: R-02
**Ngày tạo**: 2026-12-09
**Trạng thái**: Nháp

## Mô tả
Owner/Manager xem doanh thu theo ngày của chi nhánh đang chọn ở thanh trên, dùng hợp đồng R-01. "Doanh thu" = giá trị món đã phục vụ của các bàn đã đóng (BR mục 9). Phạm vi FE.

## Kịch bản
1. Mở `/admin/reports`: mặc định 7 ngày gần nhất (giờ Việt Nam), hiện tổng (doanh thu, số phiên, số món, trung bình/phiên) và bảng từng ngày, ngày trống = 0.
2. Đổi khoảng ngày thì tải lại; khoảng sai (từ > đến, > 92 ngày) báo lỗi ngay, không gọi máy chủ.
3. Chưa chọn chi nhánh: nhắc chọn. Lỗi mạng/403/422: thông báo tiếng Việt + nút thử lại.
4. Staff/Kitchen không thấy mục và bị chuyển về `/admin` (route `managementOnly`).

## Yêu cầu
- Tiền hiển thị bằng `formatVnd`; mobile-first (bảng cuộn ngang được).

## Ngoài phạm vi
Theo tuần/tháng (R-03), biểu đồ, xuất CSV (R-08), tổng hợp toàn chuỗi (R-09).

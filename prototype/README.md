# Prototype Sora Restaurant

Bản chạy thử giao diện (một file HTML, không cần build) theo [tài liệu nghiệp vụ](../docs/nghiep-vu.md).

Mở `index.html` bằng trình duyệt. Dữ liệu là mẫu, lưu trong `localStorage` của trình duyệt; bấm "Khôi phục dữ liệu mẫu" ở thanh bên để làm lại từ đầu.

## Có gì trong bản thử

- **Vai trò demo** (đổi ở thanh trên cùng): Chủ chuỗi, Quản lý CN, Phục vụ, Bếp / Bar.
- **Doanh thu**: KPI, biểu đồ kỳ này so với kỳ trước, theo chi nhánh, món bán chạy, theo khung giờ. Số liệu 60 ngày là dữ liệu mẫu.
- **Phục vụ**: sơ đồ bàn, xác nhận lượt gọi, chờ bưng, yêu cầu gọi nhân viên, đóng bàn.
- **Bếp / Bar**: phiếu theo trạm, cũ nhất lên đầu.
- **Thực đơn**: menu chung, giá / trạng thái / bật-tắt bán riêng từng chi nhánh.
- **Duyệt món**: Quản lý đề xuất món riêng, Chủ chuỗi duyệt hoặc từ chối.
- **Bàn & QR**: mã QR theo bàn, đổi QR, cài đặt xác nhận đơn.
- **Khách (demo)**: màn hình điện thoại của khách khi quét QR.
- **Thông báo**: chuông + toast theo vai trò và chi nhánh; mở 2 tab để thấy đồng bộ.

Giao diện theo phong cách shadcn/ui, ưu tiên mobile; đã kiểm tra ở 390px, 820px và 1366px.

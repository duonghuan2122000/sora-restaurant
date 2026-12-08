# Đặc tả: Tải QR PNG/SVG từng bàn + nút đổi QR (D-07)

**Mã PBI**: D-07
**Hạng mục lộ trình**: D-07
**Phạm vi**: FE, 2 giờ. Phụ thuộc: D-05 (màn bàn), D-06 (hđ, `POST /branches/{id}/tables/{tableId}/rotate-qr`).

## Yêu cầu
- FR-001: Mỗi bàn trên màn bàn có nút "Tải PNG" và "Tải SVG"; QR mã hóa `<origin>/m/<mã-chi-nhánh>/<qr_token>` (nghiệp vụ mục 5).
- FR-002: Tên file tải về `qr-<tên-bàn>.png|svg`.
- FR-003: Nút "Đổi QR" có bước xác nhận (cảnh báo token cũ hết hiệu lực, phải in lại); gọi D-06, cập nhật token mới trong danh sách; lỗi API hiển thị thông báo, giữ nguyên danh sách.
- FR-004: Chống bấm lặp khi đang đổi.

## Ngoài phạm vi
PDF in hàng loạt (D-08), QR chung chi nhánh (D-09), logo/tên bàn in trên ảnh QR.

## Giả định (tự chọn)
- Dùng thư viện `qrcode` (npm) sinh QR phía trình duyệt; origin lấy từ `window.location.origin`.
- Xác nhận đổi QR bằng `window.confirm`.
- Phản hồi D-06 là bàn đã cập nhật (có `qr_token`).

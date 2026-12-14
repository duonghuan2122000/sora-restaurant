# Spec S-18: API gộp bàn

**Mã PBI**: S-18
**Hạng mục lộ trình**: S-18 (BE, 3 giờ, phụ thuộc S-12) — QR các bàn vào cùng phiên; không gộp khác chi nhánh.

Nhân viên/Manager/Owner gộp phiên đang mở của bàn B (nguồn) vào phiên đang mở của bàn A (đích). Món/lượt/yêu cầu gọi của phiên nguồn chuyển sang phiên đích; phiên nguồn đóng; QR của bàn B từ nay vào phiên đích. Sơ đồ bàn hiển thị cả hai bàn thuộc phiên đích.
Ngoài phạm vi: UI (S-19), realtime (RT-07), tách bàn.

Tiêu chí: gộp thành công trả `SessionRow` phiên đích; khác chi nhánh/thiếu/trùng phiên -> 422; phiên đóng -> 409 `session_closed`.

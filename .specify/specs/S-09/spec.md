# Spec S-09 — UI đóng bàn / mở lại

**Mã PBI**: S-09
**Hạng mục lộ trình**: S-09
**Phạm vi**: FE, 2 giờ. Phụ thuộc S-07 (hđ), S-08 (hđ).

- Nhân viên xem phiên bàn của chi nhánh, đóng bàn có bước xác nhận.
- Còn món Chờ xác nhận/Đang làm → server trả 409, UI hiện lỗi, giữ phiên mở (nhân viên xác nhận/hủy món trước).
- Phiên đóng trong 10 phút: Manager/Owner thấy nút "Mở lại"; Staff không thấy.
- Giả định hợp đồng API: xem `app/fe/src/lib/tableSessions.ts`.

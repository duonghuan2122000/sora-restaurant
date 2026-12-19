---
title: Quy tắc nghiệp vụ & tình huống biên (BR-01…BR-17)
date: 2026-12-05
tags: [nghiep-vu, quy-tac, bien]
sources: [docs/nghiep-vu.md#7-quy-tắc-nghiệp-vụ--tình-huống-biên]
---

# Quy tắc nghiệp vụ & tình huống biên

Nguyên tắc chung: **giá và tình trạng món luôn lấy từ server** tại thời điểm gửi; mọi thay đổi giá và hủy món đều có người chịu trách nhiệm và để lại dấu vết (`audit_logs`).

| Mã | Tình huống | Xử lý | Liên quan |
| --- | --- | --- | --- |
| BR-01 | Món hết giữa lúc khách đang chọn | Menu cập nhật real-time; nếu đã trong giỏ, khi gửi báo "Món X vừa hết", cho bỏ món | [[luong-khach-goi-mon]], [[thoi-gian-thuc]] |
| BR-02 | Đổi giá khi khách đã có món trong giỏ | Khi gửi báo giá mới, khách xác nhận lại; món đã gửi giữ giá cũ | [[luong-khach-goi-mon]] |
| BR-03 | Khách bấm Gửi nhiều lần / mạng chập chờn | Khóa idempotency theo lượt gửi; server chỉ tạo 1 lượt gọi | [[luong-khach-goi-mon]] |
| BR-04 | Ai đó chụp QR về nhà rồi gọi bậy | Bước xác nhận của Staff chặn; tùy chọn chỉ cho gọi khi bàn đã mở; có thể đổi QR | [[ban-va-qr]], [[xu-ly-don-va-kds]] |
| BR-05 | Nhiều người cùng bàn gọi cùng lúc | Mỗi người giỏ riêng, gửi thành các lượt gọi riêng trong cùng phiên | [[luong-khach-goi-mon]] |
| BR-06 | Khách còn mở trang sau khi bàn đã đóng | Trang hiện "Cảm ơn quý khách", không gọi được; quét lại QR mới tạo phiên mới | [[xu-ly-don-va-kds]] |
| BR-07 | Ngoài giờ mở cửa / ngày nghỉ của chi nhánh | Menu chỉ xem; nút gọi món khóa, hiện giờ mở cửa tiếp theo | [[luong-khach-goi-mon]], [[menu-va-da-chi-nhanh]] |
| BR-08 | Món có khung giờ bán | Ngoài khung giờ: hiện nhưng không gọi được, ghi "Bán từ 6:00" | [[menu-va-da-chi-nhanh]] |
| BR-09 | Hủy món đã nấu | Chỉ Manager/Owner; bắt buộc lý do; tính vào báo cáo hủy. S-05: API `POST /branches/{branch}/order-items/{id}/cancel` — món `pending` Staff hủy được không cần lý do; món `cooking` chỉ Owner/Manager và bắt buộc lý do (≤ 500 ký tự, tự do). S-06: hộp thoại hủy món gợi ý "Khách đổi ý / Làm sai / Hết nguyên liệu" ở `/admin/orders` (món chờ) và `/kds` (món đang làm, chỉ Owner/Manager) | [[xu-ly-don-va-kds]], [[vai-tro-va-quyen]], [[bao-cao]] |
| BR-10 | Xóa món/danh mục đang có trong phiên chưa đóng | Cho xóa mềm; phiên đang mở vẫn hiện tên và giá cũ | [[menu-va-da-chi-nhanh]] |
| BR-11 | Phiên bàn mở quá lâu không hoạt động | Sau 6 giờ không có lượt gọi và chưa có món → tự đóng; có món → chỉ cảnh báo, không tự đóng | [[xu-ly-don-va-kds]] |
| BR-12 | Khách mất mạng khi đang chọn | Giỏ lưu trên máy; trang hiện "Mất kết nối", tự nối lại và đồng bộ | [[luong-khach-goi-mon]], [[thoi-gian-thuc]] |
| BR-13 | Owner đổi giá chung khi chi nhánh đã có giá riêng | Giá riêng được giữ; màn xác nhận liệt kê chi nhánh không bị ảnh hưởng, cho chọn áp dụng đè lên cả giá riêng | [[menu-va-da-chi-nhanh]] |
| BR-14 | Owner xóa/ẩn món trong menu chung | Món biến mất mọi chi nhánh; phiên đang mở giữ nguyên món đã gọi | [[menu-va-da-chi-nhanh]] |
| BR-15 | QR của chi nhánh A bị mang sang chi nhánh B | QR luôn mở menu và gửi đơn về chi nhánh A theo token; không suy theo vị trí | [[ban-va-qr]] |
| BR-16 | Chi nhánh tạm đóng còn phiên đang mở | Không cho tạm đóng tới khi mọi phiên đã đóng | [[menu-va-da-chi-nhanh]] |
| BR-17 | Giới hạn mỗi lượt gọi | Tối đa 50 dòng và 99 phần/dòng; vượt → hỏi lại khách để tránh gõ nhầm | [[luong-khach-goi-mon]] |

## Liên quan
Mọi page nghiệp vụ nên trỏ ngược về đây khi hiện tượng biên liên quan. Xem [[lo-trinh-trien-khai]] để biết mã hạng mục nào implement quy tắc nào (vd. BR-13 ↔ Q-03/Q-04; BR-03/BR-17 ↔ H-03).

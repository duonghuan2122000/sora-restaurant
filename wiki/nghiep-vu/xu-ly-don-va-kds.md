---
title: Xử lý đơn & màn hình bếp (KDS)
date: 2026-12-05
tags: [nghiep-vu, don, kds, bep]
sources: [docs/nghiep-vu.md#6-xử-lý-đơn]
---

# Xử lý đơn & màn hình bếp (KDS)

Đơn đi theo từng món: nhân viên xác nhận lượt gọi, món tự chia về đúng màn Bếp/Bar, bếp bấm xong, nhân viên bưng ra và đánh dấu đã phục vụ.

## Vòng đời trạng thái

**Từng món** (`order_items.status`):
```
Chờ xác nhận --[NV xác nhận]--> Đang làm --[Bếp làm xong]--> Sẵn sàng --[Bưng ra bàn]--> Đã phục vụ
Chờ xác nhận --[khách/NV hủy]--> Đã hủy
Đang làm --[NV hủy, ghi lý do]--> Đã hủy
```

**Phiên bàn** (`table_sessions.status`):
```
Đang mở --[NV đóng bàn khi khách về]--> Đã đóng
```

Món hủy không tính vào tổng nhưng vẫn lưu kèm người hủy và lý do. Sau khi phiên Đã đóng, lần quét QR tiếp theo mở phiên mới. Mọi đơn, KDS và thông báo chỉ trong phạm vi chi nhánh của bàn.

## Xác nhận đơn
- Mặc định: **nhân viên xác nhận từng lượt gọi** trước khi xuống bếp (chặn khách gọi đùa) — `branches.auto_confirm = false`. Chủ quán có thể bật **Tự động xác nhận**.
- Lượt gọi chờ quá 3 phút chưa xác nhận → nhắc bằng âm thanh + tô đỏ trên màn Staff.
- Nhân viên có thể sửa lượt gọi trước khi xác nhận (bớt món, sửa ghi chú) và thêm món hộ khách.

## Màn hình bếp (KDS)
- Mỗi trạm (Bếp, Bar) chỉ thấy món thuộc trạm mình; thẻ theo lượt gọi: số bàn, giờ gọi, thời gian đã chờ, món + tùy chọn + ghi chú (tô nổi).
- Sắp xếp **cũ nhất lên đầu**; thẻ quá 15 phút đổi màu cảnh báo (ngưỡng cấu hình được).
- Bấm từng món hoặc cả thẻ để chuyển Đang làm → Sẵn sàng; có nút Hoàn tác trong 10 giây.
- **Chế độ gộp món**: "Phở bò × 7" tổng hợp từ nhiều bàn để bếp nấu theo mẻ.

## Thông báo thời gian thực

| Sự kiện | Ai nhận | Cách báo |
| --- | --- | --- |
| Lượt gọi mới | Staff chi nhánh | Âm thanh + thẻ trên sơ đồ bàn |
| Lượt gọi được xác nhận | Kitchen liên quan chi nhánh | Thẻ mới trên KDS + âm thanh |
| Món sẵn sàng | Staff | Danh sách "Chờ bưng" |
| Gọi nhân viên | Staff | Âm thanh + bàn nhấp nháy |
| Đổi trạng thái món, hủy món, đóng bàn | Khách tại bàn | Cập nhật trang "Đơn của bàn" |
| Món vừa hết/đổi giá | Mọi khách xem menu chi nhánh đó | Món cập nhật ngay trên menu |

Xem [[thoi-gian-thuc]] cho tên kênh cụ thể.

## Đóng bàn
- Nhân viên đóng bàn khi khách rời; phiên lưu toàn bộ món đã gọi, món hủy, tổng tiền món đã **phục vụ**.
- Bàn còn món Chờ xác nhận hoặc Đang làm → cảnh báo, phải xác nhận/hủy trước khi đóng.
- **Mở lại phiên vừa đóng nhầm**: trong 10 phút, chỉ Manager/Owner, ghi nhật ký.

## Liên quan
[[luong-khach-goi-mon]] (gửi đơn tạo order_batch) · [[ban-va-qr]] (sơ đồ bàn, chuyển/gộp/mở bàn) · [[quy-tac-nghiep-vu]] (BR-09, BR-11) · [[mo-hinh-du-lieu]] (`order_batches`, `order_items`) · [[vai-tro-va-quyen]] · [[lo-trinh-trien-khai]] (Làn H, S, K)

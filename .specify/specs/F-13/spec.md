# F-13 — Ngoài giờ mở cửa / ngoài khung giờ món

**Mã PBI**: F-13
**Hạng mục lộ trình**: F-13
Phạm vi FE, 3 giờ, phụ thuộc F-07, B-05.

- BR-07: chi nhánh đóng cửa → menu chỉ xem, không chọn món, "Xem giỏ" khóa; MenuHeader đã hiện giờ mở tiếp theo.
- BR-08: món `available_now=false` → hiện nhưng không gọi được, nhãn "Bán từ <sale_from>".
- Ngoài phạm vi: nối API menu thật (E-11), kiểm tra lại ở server khi gửi đơn.

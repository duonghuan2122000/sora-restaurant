# K-03 API chuyển món / cả thẻ Đang làm → Sẵn sàng, hoàn tác (BE)
**Mã PBI**: K-03
**Hạng mục lộ trình**: K-03
Phạm vi BE, 2 giờ, phụ thuộc K-01. Bếp chuyển một món hoặc cả thẻ (lượt gọi) `cooking` → `ready`, và hoàn tác `ready` → `cooking`. Không realtime (RT-05).
Điều kiện: đúng trạm của người dùng, đúng chi nhánh, phiên còn mở; khóa dòng (FOR UPDATE). Không audit (S-01 không audit chuyển trạng thái món).

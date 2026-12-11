# H-05 — Xử lý lỗi hết món / đổi giá khi gửi
**Mã PBI**: H-05
**Hạng mục lộ trình**: H-05 (FE, 3 giờ, phụ thuộc H-04)
- BR-01: gửi mà món hết/không còn bán/ngoài khung giờ → báo trên dòng, khách bỏ món rồi gửi lại.
- BR-02: giá đổi → hiện giá mới, khách "Đồng ý giá mới" rồi gửi lại với giá đó.
- Nút gửi khóa khi còn dòng bị chặn. Lỗi 422 theo dòng `line_<i>` từ H-03.

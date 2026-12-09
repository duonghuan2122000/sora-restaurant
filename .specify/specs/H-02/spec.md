# Đặc tả: Hàm kiểm tra và định giá giỏ ở server

**Mã PBI**: H-02
**Hạng mục lộ trình**: H-02
**Phạm vi**: BE, 3 giờ. Phụ thuộc E-10, H-01.

## Yêu cầu
- Nhận chi nhánh, danh sách dòng (món, số lượng, tùy chọn, giá khách đã thấy) và giờ hiện tại; trả kết quả từng dòng.
- Lỗi theo dòng: món không còn bán, hết món (BR-01), đổi giá (BR-02), ngoài khung giờ (BR-08), tùy chọn sai, số lượng sai.
- Giá luôn tính lại từ menu hiệu lực: đơn giá = giá hiệu lực + phụ thu tùy chọn; tiền là số nguyên VNĐ.
- Ngoài phạm vi: endpoint gửi đơn (H-03), khung giờ của danh mục.

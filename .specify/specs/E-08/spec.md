# Đặc tả: E-08

**Mã PBI**: E-08
**Hạng mục lộ trình**: E-08

Hết tùy chọn trong màn báo hết món (FE, 2 giờ). Trên `/admin/sold-out`, thêm khu "Tùy chọn" liệt kê nhóm tùy chọn và từng lựa chọn kèm công tắc Đang bán / Tạm hết theo chi nhánh đang chọn, dùng API E-07 (`GET/PUT /branches/{branch}/option-sold-out`).

- Nhân viên bật/tắt hết một tùy chọn; UI chỉ đổi sau khi API thành công, lỗi thì giữ trạng thái cũ và báo lỗi.
- Ô tìm bỏ dấu lọc cả tùy chọn (theo tên tùy chọn hoặc nhóm).
- Chưa chọn chi nhánh: nhắc, không gọi API.
- Ngoài phạm vi: ẩn tùy chọn ở menu khách (đã thuộc hạng mục khác), tự mở bán lại.

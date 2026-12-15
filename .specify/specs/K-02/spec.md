# Đặc tả: Màn KDS: thẻ theo lượt gọi

**Mã PBI**: K-02
**Hạng mục lộ trình**: K-02

Phạm vi FE. Phụ thuộc K-01 (hợp đồng, đã merge), N-18. Tiêu chí: bàn, giờ gọi, thời gian chờ, ghi chú tô nổi.

- FR-001: `/kds` hiện mỗi lượt gọi (`batch_id`) một thẻ gồm bàn, giờ gọi (cooking_at sớm nhất), số phút chờ, ghi chú lượt và ghi chú món tô nổi.
- FR-002: Bếp lấy trạm từ tài khoản (không gửi `?station`); owner/manager chọn trạm (mặc định bếp).
- FR-003: Có trạng thái tải, rỗng, lỗi + thử lại; cập nhật thời gian chờ và dữ liệu mỗi 30 giây.
- Ngoài phạm vi: chuyển trạng thái (K-04), đổi màu quá ngưỡng (K-05), gộp món (K-06), realtime (RT-05).

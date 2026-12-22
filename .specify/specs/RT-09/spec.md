# Spec RT-09 — Âm thanh khi có lượt gọi mới / thẻ KDS mới

**Mã PBI**: RT-09
**Hạng mục lộ trình**: RT-09 (FE, 2 giờ, phụ thuộc RT-04, RT-05)

- Màn nhân viên `/admin/orders` và KDS `/kds` phát beep khi sau một lần tải lại im lặng (do sự kiện realtime RT-04/RT-05 hoặc thăm dò) xuất hiện lượt gọi/thẻ có id mới.
- Trình duyệt chặn tự phát: có nút "Bật âm thanh" (tạo AudioContext từ cú bấm), mặc định tắt.
- Không kêu ở lần tải đầu hoặc khi đổi chi nhánh/trạm. Không thêm file âm thanh (WebAudio beep).

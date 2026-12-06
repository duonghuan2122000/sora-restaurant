# Ghi chú cho wiki: H-01

- Đã làm: migration và model cho `order_batches` và `order_items` (làn BE), phụ thuộc F-01.
- File code chính: `app/be/database/migrations/2026_12_06_000040_create_order_batches_table.rs`, `app/be/database/migrations/2026_12_06_000041_create_order_items_table.rs`, `app/be/src/models/order_batch.rs`, `app/be/src/models/order_item.rs`, `app/be/tests/order_batches.rs`.
- Quyết định mới: mốc thời gian từng trạng thái món là các cột riêng trên `order_items` (không bảng lịch sử).
- Quyết định mới: trạng thái lưu chuỗi chữ thường (`pending`, `cooking`, `ready`, `served`, `cancelled`); lượt gọi `pending` → `confirmed`; nguồn `guest` / `staff`.
- Quy tắc: `order_batches.idempotency_key` unique (BR-03); `order_items.item_id` không cascade (BR-10).
- Trang wiki nên cập nhật: `wiki/nghiep-vu/` (xử lý đơn, trạng thái món), `wiki/cong-nghe/` (mô hình dữ liệu, migration), `wiki/lo-trinh/` (đánh dấu H-01 đã xong).
- Còn lại cho hạng mục sau: H-02 kiểm tra và định giá giỏ; snapshot khi đổi giá chưa có test tích hợp với `menu_items`.

# Kế hoạch triển khai: H-01 — Lưu lượt gọi món và từng món

**Mã PBI**: H-01 · **Phạm vi**: BE (một làn, chế độ gọn, plan và tasks viết một lượt)

## File thêm mới

- `app/be/database/migrations/2026_12_06_000040_create_order_batches_table.rs`: bảng `order_batches`, khóa gửi unique, FK tới `table_sessions` (không cascade để giữ lịch sử).
- `app/be/database/migrations/2026_12_06_000041_create_order_items_table.rs`: bảng `order_items`, snapshot tên/giá/tùy chọn, 5 cột mốc thời gian nullable, FK `batch_id` cascade, FK `item_id` không cascade.
- `app/be/src/models/order_batch.rs`, `app/be/src/models/order_item.rs`: model `#[model]`.
- `app/be/tests/order_batches.rs`: kiểm tra cột, mặc định `guest`/`pending`, khóa gửi unique.

## File sửa

- `app/be/src/models/mod.rs`: khai báo và re-export hai model mới.

## Quyết định kỹ thuật

- Mốc thời gian theo trạng thái là cột riêng trên `order_items` (không bảng lịch sử), theo spec mục Giả định.
- Trạng thái lưu chuỗi chữ thường: `pending`, `cooking`, `ready`, `served`, `cancelled`; kiểm tra tập giá trị ở tầng ứng dụng (H-02+).
- Tiền là `big_integer unsigned` (VNĐ nguyên); `qty` mặc định 1; giới hạn BR-17 để tầng ứng dụng.
- Migration forward-only, mỗi bảng một file (quy ước MySQL DDL).

## Rủi ro và BR liên quan

- BR-03: khóa `idempotency_key` unique ở DB.
- BR-10: `item_id` không cascade, dòng đơn còn khi món gốc xóa mềm.
- Chưa có test snapshot thật (đổi giá sau khi gọi): cần `menu_items` đầy đủ cột, để sang H-02/H-03.

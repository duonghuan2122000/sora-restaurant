# Kế hoạch triển khai: R-00 — Seeder đơn mẫu nhiều ngày, nhiều chi nhánh

## File thêm/sửa

- `app/be/database/seeders/orders.rs` (mới): seeder `orders()` — sinh menu/khu vực/bàn mẫu nếu thiếu, rồi với mỗi chi nhánh × mỗi ngày trong 10 ngày gần nhất, tạo vài `table_sessions` đã `closed` kèm `order_batches`/`order_items` (một số `served`, một số `cancelled`), mốc thời gian (`confirmed_at`, `cooking_at`, `ready_at`, `served_at`/`cancelled_at`) tăng dần hợp lý.
- `app/be/database/seeders/mod.rs` (sửa): `mod orders; pub use orders::orders;`, gọi `orders().await?;` trong `database()` sau `users()`.
- `app/be/tests/seeders.rs` (sửa): thêm test cho seeder `orders` (số lượng, doanh thu > 0, có món hủy, idempotent khi chạy lại).

## Quyết định kỹ thuật chính

- Tái dùng pattern seeder hiện có (`#[seeder]`, kiểm tra tồn tại trước khi insert, gọi seeder phụ thuộc trước — giống `users()` gọi `branches()`).
- Đánh dấu "dữ liệu mẫu" của seeder này bằng `idempotency_key` có tiền tố cố định (`seed-r00-...`) để chạy lại không tạo trùng: trước khi insert theo (branch, ngày), kiểm tra đã có `order_batches.idempotency_key` với tiền tố đó cho ngày/chi nhánh đó chưa, có rồi thì bỏ qua.
- Dùng raw SQL (`db::query!`) để chèn timestamp cụ thể trong quá khứ (không dùng `CURRENT_TIMESTAMP`), tính bằng Rust (`chrono`/thời điểm hiện tại trừ số ngày) rồi truyền vào query.
- Cần tối thiểu 1 menu item khả dụng mỗi chi nhánh để tạo order_items — nếu DB chưa có category/menu_item (seeder chạy độc lập trong test), seeder tự tạo 1 category + 2-3 món giá cố định (số nguyên VNĐ) gắn `branch_id = null` (menu chung) trước khi dùng.
- Cần area + table mỗi chi nhánh để tạo `table_sessions` — tự tạo nếu thiếu, theo đúng migration D-01/D-03 (name_key, qr_token unique).
- `table_sessions.items_total` = tổng `line_total` của các order_items đã `served` (không cộng hủy), đúng định nghĩa doanh thu đã chốt.

## Điểm rủi ro / BR liên quan

- BR liên quan: "Doanh thu" = giá trị món đã phục vụ của các bàn đã đóng (mục 9, docs/nghiep-vu.md) — test phải xác nhận tổng `line_total` của order_items `served` thuộc session `closed` > 0 và không gồm món `cancelled`.
- Rủi ro trùng dữ liệu khi chạy seeder nhiều lần hoặc cùng lúc với seeder nền tảng khác (`branches`, `users`) — giảm rủi ro bằng tiền tố `idempotency_key` riêng và kiểm tra tồn tại trước khi tạo bàn/khu vực/món.
- Rủi ro insert vi phạm FK (table_id/area_id/item_id) nếu tái dùng menu/bàn có sẵn trong môi trường khác với seeder nền tảng — seeder chỉ dùng dữ liệu do chính nó tạo ra hoặc branches có sẵn từ `branches()`/`users()`, không giả định cấu trúc menu cụ thể của người khác.

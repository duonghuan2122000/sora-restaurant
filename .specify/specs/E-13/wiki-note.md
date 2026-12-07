# Wiki note: E-13 — Sửa race condition khi sửa giá riêng chi nhánh

## Đã làm gì

Sửa race condition ở API sửa giá riêng của món theo chi nhánh (`PUT /branches/{branch}/item-prices/{item}`):
khi 2 request cùng branch_id+item_id gửi đồng thời, cách cũ (`SELECT COUNT` rồi rẽ nhánh INSERT/UPDATE) có thể
khiến cả hai cùng INSERT, vi phạm unique key và trả lỗi 500. Đổi sang `INSERT ... ON DUPLICATE KEY UPDATE`
(ghi nguyên tử ở mức DB).

## File code chính

- `app/be/src/http/handlers/branch_item_prices.rs` — hàm `update`: thay `SELECT COUNT` + rẽ nhánh INSERT/UPDATE
  bằng một câu `db::query!` duy nhất `INSERT ... ON DUPLICATE KEY UPDATE price = VALUES(price), updated_at = NOW()`.
- `app/be/tests/branch_item_prices.rs` — test mới `hai_request_dong_thoi_cung_branch_item_khong_loi_500`
  (dùng `tokio::join!` gửi 2 request `PUT` đồng thời, assert cả hai trả 200).
- `app/be/Cargo.toml` — thêm `tokio = { version = "1", features = ["macros"] }` vào `[dev-dependencies]`
  (cần cho `tokio::join!` trong test).

## Quyết định / quy tắc mới

- Mẫu chung cho các API "ghi đè theo chi nhánh" có khả năng đụng race condition tương tự (vd. `branch_item_overrides.rs`,
  `branch_item_sold_out.rs` — cùng pattern `SELECT COUNT` rồi rẽ nhánh): nên cân nhắc áp dụng cùng cách
  `INSERT ... ON DUPLICATE KEY UPDATE` nếu phát hiện lỗi 500 tương tự (chưa sửa trong hạng mục này, ngoài phạm vi).
- Ghi nhận: query builder `db::table(...).upsert(...)` của `laravel-rust 0.1.6` (beta) có một lỗi tái lập được
  dưới tải đồng thời thật (đôi khi sinh ra INSERT thuần không có ON DUPLICATE) — tạm dùng raw SQL qua `db::query!`
  cho các upsert cần đảm bảo đúng dưới concurrency, thay vì `db::table().upsert()`, cho tới khi framework fix.
- Môi trường dev/test cục bộ nếu cài MariaDB (không phải MySQL 8 như CI), đọc `DATABASE_URL` từ `.env.testing`
  đôi khi không nhận đúng dialect MariaDB — nếu gặp lỗi SQL syntax lạ liên quan dialect, thử set `DATABASE_URL`
  qua biến môi trường shell khi chạy `cargo test` thay vì chỉ để trong file.

## Trang wiki nên cập nhật

- Trang về nghiệp vụ giá riêng chi nhánh (liên quan E-03/E-13) — ghi chú về race condition đã sửa.
- Trang công nghệ về `laravel-rust`/database (nếu có) — ghi chú về lỗi builder `upsert()` nói trên, và lưu ý
  môi trường test MariaDB cục bộ.

# Kế hoạch triển khai: E-13 — Sửa race condition khi sửa giá riêng chi nhánh

**PBI**: E-13 (chế độ gọn — viết cùng lượt với tasks.md)

## File sẽ sửa

- `app/be/src/http/handlers/branch_item_prices.rs` — hàm `update`: bỏ `SELECT COUNT` + rẽ nhánh INSERT/UPDATE, thay bằng một câu `INSERT ... ON DUPLICATE KEY UPDATE price = VALUES(price), updated_at = NOW()` dựa trên unique key `(branch_id, item_id)` đã có (migration E-01).
- `app/be/tests/` — thêm test file riêng (hoặc thêm vào test hiện có nếu đã có file test cho `branch_item_prices`) cho race condition: gửi 2 request đồng thời (`tokio::join!` hai `app.put(...)`) cùng branch_id+item_id, assert cả hai trả 200.

## Quyết định kỹ thuật chính

- Dùng `INSERT ... ON DUPLICATE KEY UPDATE price = VALUES(price), updated_at = NOW()` (raw SQL qua `db::query!`, giữ phong cách các hàm khác trong file) thay cho đọc-rồi-rẽ-nhánh — nguyên tử ở mức DB, loại race condition giữa `SELECT COUNT` và INSERT. `VALUES(col)` là cú pháp tương thích cả MySQL và MariaDB.
  - Đã thử dùng `db::table(...).upsert(...)` (query builder, API khuyến nghị trong docs) nhưng gặp một lỗi tái lập được của framework `laravel-rust 0.1.6` (beta): dưới tải đồng thời thật (2 request cùng lúc), một trong hai lần ghi thực thi một `INSERT` thuần không có `ON DUPLICATE KEY UPDATE` dù code Rust luôn gọi `.upsert(...)` — nghi là lỗi cache/biên dịch câu lệnh của builder dưới điều kiện đua tranh (chưa rõ nguyên nhân sâu, ngoài phạm vi 1h của hạng mục để debug thư viện). Chuyển sang raw SQL loại bỏ hoàn toàn vấn đề này, test đồng thời pass ổn định.
- `before` (giá trước khi sửa, dùng cho audit + `record_price_change`) vẫn lấy qua `current()` trước khi ghi — chấp nhận giá trị này có thể lệch trong trường hợp đua tranh hiếm (đã ghi rõ ở spec, phần Giả định); không ảnh hưởng tới giá trị cuối cùng lưu trong DB.
- Giữ nguyên `base_price`, `log`, `rules::record_price_change` — không đổi hành vi nghiệp vụ khác.
- Không đổi `destroy` (API trở về giá chung) — ngoài phạm vi.

## Điểm rủi ro / BR liên quan

- BR liên quan: mục "Giá hiệu lực = giá riêng chi nhánh nếu có..." (docs/nghiep-vu.md dòng ~161) — không đổi ngữ nghĩa giá hiệu lực, chỉ đổi cách ghi.
- Môi trường dev/test cục bộ cài MariaDB (không phải MySQL 8 như CI) và mặc định không nhận diện đúng dialect MariaDB qua `.env.testing` (DATABASE_URL scheme `mysql://`/`mariadb://` không được áp dụng nhất quán khi đọc từ file — phải set qua biến môi trường shell `DATABASE_URL` mới nhận đúng driver `MariaDB`). Không phải lỗi code của hạng mục này; ghi lại để tránh mất thời gian điều tra lại.
- Test đồng thời dùng `tokio::join!` hai lần gọi `app.put(...)` trên cùng `app` test instance (cần thêm `tokio` vào `[dev-dependencies]` trong `Cargo.toml`, trước đó chỉ dùng gián tiếp qua `laravel-rust`).

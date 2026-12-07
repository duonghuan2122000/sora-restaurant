# Bằng chứng test: R-00 — Seeder đơn mẫu nhiều ngày, nhiều chi nhánh

## T001 + T002 — Seeder `orders()` nối vào `database()`

- Input: chạy `seeders::database()` trên DB trống (đã migrate).
- Expected: không lỗi; có category/item/area/table mẫu, nhiều `table_sessions` đã `closed` kèm `order_batches`/`order_items` trải trên 2 chi nhánh, 10 ngày (trừ 1 ngày trống ở chi nhánh thứ hai).
- Actual: khớp — xem test T003 bên dưới xác nhận qua truy vấn trực tiếp.
- Kết quả: PASS.

## T003 — `seed_don_mau_nhieu_ngay_nhieu_chi_nhanh` (`app/be/tests/seeders.rs`)

- Input: `app.seed(seeders::database).await`, sau đó truy vấn tổng hợp theo `idempotency_key LIKE 'seed-r00-%'`.
- Expected:
  - Dữ liệu trải trên 2 chi nhánh.
  - Trải trên ≥ 7 ngày khác nhau.
  - Có ít nhất 1 `order_items.status = 'cancelled'`.
  - Tổng `line_total` của `order_items.status = 'served'` thuộc `table_sessions.status = 'closed'` > 0 (đúng định nghĩa "doanh thu" đã chốt).
  - Có ít nhất 1 `table_sessions` đã đóng với `items_total = 0` (toàn bộ món bị hủy).
- Actual: tất cả assert đều đạt.
- Kết quả: PASS.

## T004 — `chay_lai_seed_khong_tao_trung` (mở rộng)

- Input: gọi `seeders::database()` 2 lần liên tiếp trên cùng DB test.
- Expected: số lượng `order_batches`/`order_items` (cùng các bảng đã có từ trước: brand_settings, branches, users, user_branches) không tăng ở lần gọi thứ 2.
- Actual: số lượng giữ nguyên giữa 2 lần gọi.
- Kết quả: PASS.

## T005 — `cargo test --test seeders`

```
running 4 tests
test seed_don_mau_nhieu_ngay_nhieu_chi_nhanh ... ok
test seed_tao_du_du_lieu_mau ... ok
test mat_khau_mau_duoc_bam ... ok
test chay_lai_seed_khong_tao_trung ... ok

test result: ok. 4 passed; 0 failed; 0 ignored; 0 measured; 0 filtered out; finished in 0.52s
```

Log đầy đủ: `.specify/specs/R-00/evidence/cargo-test-seeders.log`.

## Kiểm tra toàn hệ thống trước khi báo xong

- `cargo fmt --check`: PASS (không có thay đổi).
- `cargo clippy --all-targets`: PASS (không có warning/error).
- `cargo test` (toàn bộ, 47 test binary): PASS — xem `.specify/specs/R-00/evidence/cargo-test-full.log`.

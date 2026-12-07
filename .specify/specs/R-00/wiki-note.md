# Wiki note: R-00 — Seeder đơn mẫu nhiều ngày, nhiều chi nhánh

- **Đã làm**: thêm seeder `orders()` sinh dữ liệu mẫu nhiều ngày (10 ngày), nhiều chi nhánh (2 chi nhánh mẫu hiện có), gồm bàn/khu vực/món mẫu riêng (tiền tố "mẫu R-00"), `table_sessions` đã `closed` kèm `order_batches`/`order_items` (đa số `served`, một số `cancelled`). Nối vào seeder tổng `database()` sau `users()`. Idempotent: gate theo `idempotency_key` tiền tố `seed-r00-`.
- **File code chính**:
  - `app/be/database/seeders/orders.rs` (mới)
  - `app/be/database/seeders/mod.rs` (gọi `orders()` trong `database()`)
  - `app/be/tests/seeders.rs` (test mới `seed_don_mau_nhieu_ngay_nhieu_chi_nhanh`, mở rộng `chay_lai_seed_khong_tao_trung`)
- **Quyết định/quy tắc mới**:
  - Dữ liệu mẫu đánh dấu bằng `idempotency_key` tiền tố `seed-r00-` để chạy lại `cargo run -- db:seed` không tạo trùng.
  - Có chủ đích tạo các trường hợp biên cho báo cáo sau này: 1 ngày trống ở 1 chi nhánh, 1 phiên bàn có doanh thu = 0 (toàn bộ món bị hủy), nhiều món `cancelled` rải theo chu kỳ.
  - "Doanh thu" tính trong seeder (và test) = tổng `line_total` của `order_items.status = 'served'` thuộc `table_sessions.status = 'closed'` — khớp định nghĩa đã chốt trong `docs/nghiep-vu.md` mục 9.
- **Trang wiki nên cập nhật**: `wiki/nghiep-vu/` (mục báo cáo/doanh thu, nếu có trang riêng) nên ghi chú là R-00 đã có seeder nền cho R-01/R-04/R-06/R-07; `wiki/cong-nghe/` (nếu có trang về database/seeders) nên thêm `orders.rs` vào danh sách seeder theo làn; `wiki/lo-trinh/` cập nhật trạng thái R-00 đã xong khi gộp batch.

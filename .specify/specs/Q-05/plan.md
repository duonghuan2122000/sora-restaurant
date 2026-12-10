# Kế hoạch: Q-05 (chế độ gọn, chỉ BE)
- Thêm `bulk` + `bulk_price` vào `app/be/src/http/handlers/pricing.rs`; route trong nhóm Owner của `app/be/src/routes/web.rs`.
- Tái dùng `rules::round_price`, `check_compare`, `record_price_change`, `audit::record`.
- Quyết định: không đè giá riêng chi nhánh (phạm vi ít nhất); món vi phạm bị bỏ qua thay vì lỗi cả lô; làm tròn dùng hằng PRICE_STEP (chưa có cấu hình thật).
- Test: `app/be/tests/bulk_price.rs` + unit test `bulk_price`.

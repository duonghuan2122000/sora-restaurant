# Kế hoạch kỹ thuật: Q-01 — Lịch sử đổi giá món

**Chế độ**: gọn (BE, 2h, 1 làn, không [CẦN LÀM RÕ])

## File thêm/sửa

- `app/be/database/migrations/2026_12_07_000060_create_price_history_table.rs` (mới) — bảng `price_history` theo ERD docs/nghiep-vu.md mục 9.
- `app/be/src/services/menu_items.rs` — thêm `record_price_change(item_id, branch_id, before, after, changed_by)`: bỏ qua khi `before` là `None` hoặc `before == after`.
- `app/be/src/http/handlers/menu_items.rs` (`update`, C-04) — gọi `record_price_change(id, None, Some(before.price), after.price, user.id)`.
- `app/be/src/http/handlers/branch_item_prices.rs` (`update`, `destroy`, E-03) — gọi `record_price_change` với `branch_id = Some(branch)`; ở `update`, khi chưa có override (`before = None`) thì coi giá chung hiện tại (`base`) là giá cũ (đặt giá riêng lần đầu vẫn phải ghi lịch sử theo FR-003).
- `app/be/tests/price_history.rs` (mới) — test ghi/không ghi lịch sử cho cả 2 luồng.

## Quyết định kỹ thuật

- Bảng riêng `price_history` (không tái dùng bảng `audit_log` chung) vì Q-02 cần truy vấn có cấu trúc (`old_price`, `new_price`) theo đúng ERD đã định nghĩa sẵn ở docs/nghiep-vu.md mục 9 — không đổi schema đã chốt.
- Vẫn giữ `audit::record` hiện có song song (không thay thế) — tránh phá vỡ hành vi/nhật ký chung đã có từ C-04/E-03.
- Logic gộp vào một hàm dùng chung `record_price_change` trong `services/menu_items.rs` để 2 handler không lặp code.

## Rủi ro / BR liên quan

- BR mục 4.3/4.7 (docs/nghiep-vu.md dòng ~136): "Lưu lịch sử giá: thời điểm, người sửa, giá cũ → mới" — đã đáp ứng qua FR-001..004.
- Rủi ro: quên gọi `record_price_change` ở một trong hai handler sẽ làm thiếu lịch sử một loại giá → đã rà cả `update` (C-04) và `update`/`destroy` (E-03).
- Không đổi hành vi API hiện có (response, status code) — chỉ thêm ghi dữ liệu.

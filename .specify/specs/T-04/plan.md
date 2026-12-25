# Kế hoạch triển khai: T-04 (chế độ gọn)

**File sửa**: `app/be/tests/service_batches.rs` (thêm 1 test, dùng lại helper `fixture`, `login`, `first_item`, `cancel` đã có trong file).

**Quyết định kỹ thuật**:
- Dùng `tokio::join!` gọi 2 lượt `cancel(...)` song song, giống pattern đã có ở `app/be/tests/branch_item_prices.rs` (`hai_request_dong_thoi_cung_branch_item_khong_loi_500`).
- Assert: đúng 1 trong 2 response có status 200, response còn lại 409 `item_not_cancellable`; sau cùng `order_items.status = 'cancelled'`; `COUNT(*) audit_logs WHERE action='order_item.cancel' AND entity_id=<item>` = 1.
- Không sửa handler `cancel` (`app/be/src/http/handlers/service_batches.rs`) — đã có `SELECT ... FOR UPDATE` khóa dòng, chỉ cần test xác nhận.

**Rủi ro/BR liên quan**:
- BR-09 (hủy món đang làm bắt buộc lý do) không nằm trong phạm vi test này (dùng món `pending`).
- Rủi ro: test có thể flaky nếu DB không khóa đúng dòng — nếu fail, kiểm tra lại `FOR UPDATE` trong transaction của handler trước khi coi là lỗi test.

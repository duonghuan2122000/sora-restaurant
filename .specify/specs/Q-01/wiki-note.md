# Wiki note — Q-01

**Đã làm**: Thêm bảng `price_history` và tự động ghi lịch sử đổi giá chung (C-04) và giá riêng chi
nhánh (E-03), kể cả khi chi nhánh "trở về giá chung". Chưa có API đọc lịch sử (đó là Q-02).

**File code chính**:
- `app/be/database/migrations/2026_12_07_000060_create_price_history_table.rs` — schema `price_history`
  (item_id, branch_id null=giá chung, old_price, new_price, changed_by, changed_at).
- `app/be/src/services/menu_items.rs` — hàm `record_price_change(item_id, branch_id, before, after, changed_by)`.
- `app/be/src/http/handlers/menu_items.rs` (`update`) và `app/be/src/http/handlers/branch_item_prices.rs`
  (`update`, `destroy`) — gọi hàm trên.
- `app/be/tests/price_history.rs` — test mới.

**Quyết định/quy tắc mới**:
- Không ghi lịch sử khi món vừa tạo (chưa có giá cũ) hoặc khi giá gửi lên không đổi.
- Đặt giá riêng chi nhánh lần đầu (chưa có override) vẫn ghi lịch sử, coi giá chung hiện tại là giá cũ.
- Giữ nguyên `audit::record` (nhật ký chung) hiện có, `price_history` là bảng chuyên biệt bổ sung, không thay thế.

**Trang wiki nên cập nhật**: trang nghiệp vụ về quản lý giá/menu (mục giá chung + giá chi nhánh) và
trang công nghệ về schema CSDL (ERD) — thêm `price_history` vào sơ đồ/bảng đã có trong docs/nghiep-vu.md.
Trang lộ trình Làn Q nên ghi nhận Q-01 đã xong, mở đường cho Q-02/Q-03/Q-05.

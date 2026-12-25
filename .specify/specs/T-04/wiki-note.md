# Wiki note: T-04

**Đã làm**: Thêm test concurrency cho API hủy món S-05 — xác nhận khi 2 nhân viên cùng hủy một `order_item` đang `pending` gần như đồng thời, chỉ 1 request thắng (200), request còn lại nhận 409 `item_not_cancellable`, và không có dữ liệu mâu thuẫn (1 trạng thái hủy cuối, 1 dòng audit log).

**File code chính**:
- `app/be/tests/service_batches.rs` — test mới `hai_nhan_vien_huy_dong_thoi_cung_mon_chi_mot_thanh_cong` (dùng `tokio::join!`, helper `fixture`/`login`/`first_item`/`cancel` có sẵn).
- Không sửa `app/be/src/http/handlers/service_batches.rs` — handler `cancel` đã dùng `SELECT ... FOR UPDATE` trong transaction để khóa dòng, test chỉ xác nhận lại hành vi.

**Quyết định/quy tắc mới**: Không có — chỉ bổ sung test, không đổi nghiệp vụ/kỹ thuật.

**Trang wiki nên cập nhật**: `wiki/cong-nghe/` (trang về kiểm thử backend / testing conventions) — có thể thêm T-04 làm ví dụ pattern test race condition bằng `tokio::join!` (đã có tiền lệ ở `branch_item_prices.rs`, `service_request_staff.rs`).

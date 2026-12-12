# S-01 wiki note
- Đã làm: GET pending + POST confirm lượt gọi (BE). File: `app/be/src/http/handlers/service_batches.rs`, `routes/web.rs`, `tests/service_batches.rs`.
- Quyết định: confirm đưa món `pending` → `cooking` (đặt `cooking_at`); tự xác nhận khi `auto_confirm` của H-03 giữ nguyên (món vẫn pending) — cân nhắc đồng bộ ở hạng mục sau.
- Route nằm ở nhóm web (session) chứ không phải `routes/api/service.rs`, theo các API nhân viên khác.
- Test chỉ `cargo check --tests` cục bộ; chạy thật trên CI.
- Wiki nên cập nhật: lane S (service), luồng gọi món.

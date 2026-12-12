# Kế hoạch S-01
- Thêm `app/be/src/http/handlers/service_batches.rs` (pending, confirm), route trong `src/routes/web.rs` (nhóm `SERVICE` + `require_branch`, cần session).
- Xác nhận trong transaction, `SELECT ... FOR UPDATE` chống hai người bấm cùng lúc.
- Test: `app/be/tests/service_batches.rs`.

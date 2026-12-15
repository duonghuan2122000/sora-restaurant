# K-03 plan
- Sửa `app/be/src/http/handlers/kitchen_items.rs`: tách `resolve_station`, thêm `move_items` (transaction, FOR UPDATE từng món), `ready`, `batch_ready`, `undo`.
- Route trong `routes/web.rs` (nhóm KITCHEN của K-01).
- Test: `app/be/tests/kitchen_items.rs`.
- Quyết định: hoàn tác không giới hạn thời gian ở BE (10 giây do FE K-04); món sai trạm → 404; một món lỗi → rollback cả lô.

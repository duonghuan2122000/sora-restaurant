# K-03 wiki note
- Đã làm (BE): POST `/branches/{branch}/kitchen/items/{id}/ready`, `/kitchen/batches/{id}/ready`, `/kitchen/items/undo` body `{"ids":[..]}`. File: `handlers/kitchen_items.rs`, `routes/web.rs`, `tests/kitchen_items.rs`.
- Quy tắc: Kitchen dùng trạm của mình; Owner/Manager truyền `?station=`. Lỗi 404/409 `item_not_cooking`|`item_not_ready`|`no_cooking_items`|`session_closed`/422. Hoàn tác không giới hạn thời gian ở BE.
- Wiki nên cập nhật: lane K (KDS).

# K-01 wiki note
- Đã làm: GET `/branches/{branch}/kitchen/items` (BE). File: `handlers/kitchen_items.rs`, `routes/web.rs`, `tests/kitchen_items.rs`.
- Quy tắc: chỉ món `cooking` của phiên mở, đúng trạm, cũ nhất (`cooking_at`) trước; Kitchen dùng trạm của mình, Owner/Manager truyền `?station`.
- Trả danh sách phẳng; FE (K-02) gom thẻ theo `batch_id`.
- Wiki nên cập nhật: lane K (KDS), vai trò bếp/trạm.

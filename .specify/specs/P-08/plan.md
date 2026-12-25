# Kế hoạch P-08 (chế độ gọn)

- `app/be/src/events.rs`: thêm `OwnItemPending` (`broadcast(private = "user.{user_id}")`) và `OwnItemDecided` (tương tự), cùng hai hàm `notify_own_item_pending`/`notify_own_item_decided` (lỗi phát chỉ `laravel::report`, không lan lỗi).
- `app/be/src/http/handlers/own_items.rs`: `submit()` sau khi gửi duyệt thành công, truy `SELECT id FROM users WHERE role = 'owner'` rồi phát `OwnItemPending` cho từng Owner; `decide()` (dùng chung cho `approve`/`reject`) lấy `submitted_by` của bản `item_approvals` mới nhất trong cùng transaction rồi phát `OwnItemDecided` cho người đó sau khi transaction commit.
- `app/be/src/http/handlers/menu_items.rs`: đổi `name: String` thành `pub(super) name: String` trong `Item` để `own_items.rs` (cùng module `handlers`) đọc được tên món khi dựng payload thông báo.
- `app/be/tests/own_item_notifications.rs` (mới): 2 kịch bản — gửi duyệt phát tới đúng mọi Owner; từ chối phát kết quả kèm lý do tới đúng người đã gửi.
- `app/fe/src/composables/useUserChannel.ts` (mới): nghe kênh `user.{id}` (RT-02), đổi kênh theo `userId`, map 2 sự kiện `.own-item.pending`/`.own-item.decided`.
- `app/fe/src/components/admin/OwnItemNotifications.vue` (mới): toast góc dưới-phải, tự ẩn sau 8s hoặc đóng tay; gắn vào `AdminLayout.vue` (mọi màn quản trị).
- `app/fe/src/__tests__/own-item-notifications.spec.ts` (mới) + cập nhật fixture `fixtures/echo.ts` (callback nhận payload) và mock `@/lib/echo` trong `admin-layout.spec.ts`/`login-view.spec.ts` (AdminLayout nay mở kết nối Echo thật nếu không mock).

Rủi ro/BR liên quan: không làm hỏng thao tác đã lưu khi phát lỗi (theo mẫu `notify_kitchen_batch_confirmed`...); không thông báo tới người không liên quan (chỉ đúng Owner / đúng người gửi).

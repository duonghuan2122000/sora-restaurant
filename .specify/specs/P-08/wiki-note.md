# Wiki note P-08 — Thông báo món chờ duyệt / kết quả duyệt

- Đã làm: gửi duyệt món riêng (P-02) → phát `OwnItemPending` tới mọi tài khoản `role = 'owner'` trên kênh `user.{id}` (RT-02); duyệt/từ chối (P-04) → phát `OwnItemDecided` tới đúng người `submitted_by` của lần gửi duyệt gần nhất, kèm lý do nếu từ chối.
- Code chính: `app/be/src/events.rs` (2 event + 2 hàm `notify_own_item_*`), `app/be/src/http/handlers/own_items.rs` (`submit`, `decide`), `app/be/src/http/handlers/menu_items.rs` (field `name` đổi `pub(super)`); FE `app/fe/src/composables/useUserChannel.ts`, `app/fe/src/components/admin/OwnItemNotifications.vue` (gắn vào `AdminLayout.vue`, toast góc dưới-phải, tự ẩn 8s).
- Quy tắc/quyết định mới: thông báo chỉ hiện thời, không lưu lịch sử/trạng thái đã đọc (ngoài phạm vi MVP); người nhận kết quả là `submitted_by` (không phải người tạo món nếu khác); lỗi phát không làm hỏng thao tác đã lưu (theo mẫu `notify_kitchen_batch_confirmed`).
- Test: BE `app/be/tests/own_item_notifications.rs` (2 kịch bản, `broadcast::fake()`); FE `app/fe/src/__tests__/own-item-notifications.spec.ts` (4 kịch bản) + fixture `fixtures/echo.ts` cập nhật để truyền payload, và mock `@/lib/echo` thêm vào `admin-layout.spec.ts`/`login-view.spec.ts` (AdminLayout nay mở kết nối Echo thật qua `OwnItemNotifications`).
- Trang wiki nên cập nhật: `wiki/nghiep-vu/...` (món riêng chi nhánh / đa chi nhánh, mục duyệt), `wiki/cong-nghe/thoi-gian-thuc.md` (thêm kênh `user.{id}` dùng cho P-08, sau RT-02 "chưa dùng thật").
- Bằng chứng: `.specify/specs/P-08/evidence/cargo-test.log` (BE, toàn bộ suite qua), `.specify/specs/P-08/evidence/fe-test.log` (FE: 544 test qua + build qua).
- Hạng mục 2 giờ, chỉ 1 PR BE+FE gọn, không tách nhỏ.

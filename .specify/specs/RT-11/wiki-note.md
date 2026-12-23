# Ghi chú wiki: RT-11

- Đã làm: realtime cho gọi nhân viên (màn Yêu cầu + âm thanh, Sơ đồ bàn) và món sẵn sàng (màn Chờ bưng).
- Kênh `branch.{id}.service`: thêm `service.request.created`, `order.ready.changed` (Sẵn sàng và hoàn tác, một lần mỗi thao tác).
- Code: `app/be/src/events.rs`, `handlers/{service_requests,kitchen_items}.rs`, `app/fe/src/composables/useServiceChannel.ts`.
- Thăm dò 10 giây ở màn Yêu cầu và Sơ đồ bàn được giữ (thay đổi từ thiết bị khác chưa có sự kiện).
- Trang wiki nên cập nhật: realtime/Reverb, màn vận hành nhân viên.
- Phát hiện ngoài phạm vi (chưa sửa): chi nhánh `auto_confirm` tạo món ở `pending` (`handlers/orders.rs`), trong khi KDS chỉ lấy `cooking`; seeder không gán trạm cho tài khoản bếp mẫu.
- Lưu ý worktree song song: `build-dir` cargo dùng chung gây lẫn artifact; đặt `CARGO_BUILD_BUILD_DIR='{workspace-root}/target'`.

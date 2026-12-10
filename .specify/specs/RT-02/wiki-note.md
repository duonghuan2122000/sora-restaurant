# Wiki note: RT-02 — Ủy quyền kênh `user.{id}`

- Đã làm: kênh private `user.{id}` chỉ cho đúng tài khoản có id = `{id}` nghe (Owner cũng không nghe được kênh người khác); chưa đăng nhập bị từ chối.
- File chính: `app/be/src/routes/channels.rs` (`user_channel`); test thêm vào `app/be/tests/channels_realtime.rs` (3 kịch bản).
- Quyết định: không ràng buộc vai trò/chi nhánh (kênh cá nhân); dùng cho P-08 (thông báo duyệt món).
- Wiki nên cập nhật: `wiki/cong-nghe/thoi-gian-thuc.md` (đánh dấu `user.{id}` đã ủy quyền thật).
- Bằng chứng: `.specify/specs/RT-02/evidence/cargo-test.log` (đã dọn) (12 test qua). Hạng mục 1 giờ nên bỏ spec/plan/tasks riêng, ghi gộp ở đây.

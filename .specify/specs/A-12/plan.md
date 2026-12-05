# Kế hoạch A-12: Thu hồi phiên khi khóa / đặt lại mật khẩu

- Phát hiện: guard session của framework (laravel-rust 0.1.6, `guard.rs::load`) tìm user qua `Accounts::find` (chỉ `active = true`) và so khớp dấu vân tay của hash mật khẩu lưu trong phiên. Khóa → `find` trả None → phiên bị hủy; đặt lại mật khẩu → hash đổi → mọi phiên cũ (kể cả remember cookie) bị hủy. Handler A-09 đã đúng; chưa có test chứng minh cho nhiều phiên và phiên người khác.
- Không đổi handler/migration (tránh đổi schema vô ích).
- File thêm: `app/be/tests/session_revoke.rs` (3 test): khóa thu hồi nhiều phiên, phiên người khác/Owner giữ nguyên, mở khóa không làm phiên cũ sống lại; đặt lại mật khẩu thu hồi nhiều phiên và đăng nhập mới bằng mật khẩu mới; thao tác bị từ chối (403/422) không thu hồi.
- Rủi ro: nếu khóa rồi mở khóa trước khi có bất kỳ yêu cầu nào của phiên cũ thì phiên đó còn hiệu lực (framework không lưu mốc thời gian phiên). Chấp nhận, ghi vào wiki-note.

# Wiki note A-12

- Đã làm: thêm test `app/be/tests/session_revoke.rs` chứng minh khóa / đặt lại mật khẩu thu hồi mọi phiên đang mở của đúng người đó. Không đổi code chạy.
- Cơ chế: guard session của laravel-rust 0.1.6 chỉ tìm user đang `active` và đối chiếu fingerprint hash mật khẩu trong phiên; sai thì hủy phiên (và remember cookie).
- Giới hạn: khóa rồi mở khóa trước khi phiên cũ gửi yêu cầu nào thì phiên cũ vẫn dùng được (không có mốc thời gian phiên).
- Trạng thái kiểm chứng: test biên dịch được, CHƯA chạy vì môi trường không cấp được DB test (GRANT bị từ chối).
- Wiki nên cập nhật: trang tài khoản/xác thực (A-07, A-09), ghi cơ chế thu hồi phiên.

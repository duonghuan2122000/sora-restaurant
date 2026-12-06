# Wiki note: RT-01 — Ủy quyền kênh realtime theo chi nhánh

- Đã làm: thêm ủy quyền thật cho 2 kênh private `branch.{id}.service` (Owner/Manager/Staff được giao chi nhánh) và `branch.{id}.kitchen` (Owner/Manager/Kitchen được giao chi nhánh), thay cho kênh thử tạm N-05. Có test tự động 9 kịch bản (đúng/sai vai trò, đúng/sai chi nhánh, chưa đăng nhập, chi nhánh không tồn tại).
- File code chính: `app/be/src/routes/channels.rs` (hàm `branch_service`, `branch_kitchen`, `authorize_branch_channel`); test `app/be/tests/channels_realtime.rs`.
- Quyết định/quy tắc mới:
  - Tái dùng `roles::SERVICE`/`roles::KITCHEN` (đã có từ A-04) và `branches::branch_access` (A-05) cho ủy quyền kênh — không định nghĩa lại quy tắc "được giao chi nhánh" ở nơi khác.
  - Chỉ map lỗi 403/404 từ `branch_access` thành "bị từ chối" kênh; lỗi kỹ thuật khác (DB...) lan ra ngoài, không nuốt âm thầm thành từ chối — tránh false-negative khó debug.
  - Owner/Manager được nghe cả hai loại kênh (service + kitchen) của chi nhánh mình quản lý, dù không trực tiếp phục vụ/làm bếp — để theo dõi hoạt động chi nhánh.
  - Giữ nguyên kênh thử `spike.private`/`spike.denied` của N-05 (chưa gỡ, vì `broadcast_auth.rs` còn dùng); sẽ gỡ khi RT-04/RT-05 thay hẳn bằng sự kiện thật.
- Trang wiki nên cập nhật: `wiki/cong-nghe/thoi-gian-thuc.md` (đã có mục liệt kê các kênh này, nay có thể đánh dấu `branch.{id}.service`/`.kitchen` là đã ủy quyền thật, không còn chỉ là kế hoạch); `wiki/index.md` mục liên kết tới `thoi-gian-thuc`.
- Phát hiện phụ (ghi để tránh lặp lại): dưới tải cao (`cargo test` chạy nhiều test binary song song), test có thể flaky nếu lỗi DB tạm thời bị nuốt thành "từ chối" — đã tránh bằng cách chỉ map đúng 403/404 thành từ chối (xem test case T004).

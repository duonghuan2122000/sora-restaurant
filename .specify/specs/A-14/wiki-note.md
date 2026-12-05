# wiki-note A-14
- Đã làm: chụp bằng chứng giao diện chọn chi nhánh trên BE thật (MariaDB + seeder), 3 độ rộng; không đổi code.
- Ảnh: `.specify/specs/A-06/evidence/` (chon-chi-nhanh-{manager,kitchen}-*, branch-switcher-*). Lỗi: `.specify/specs/A-14/evidence/loi-phat-hien.md`.
- Phát hiện: L1 seeder thiếu created_at khiến login 500; L2 thanh trên admin vỡ ở 390/820 px; L3 nút đăng xuất ở màn chọn chi nhánh chỉ có icon.
- Dựng môi trường: `apt-get install mariadb-server`, DB sora_restaurant, user sora/secret.
- Trang wiki nên cập nhật: lộ trình (A-14 xong, L1/L2 thành hạng mục sửa), trang A-06, seeder (N-11).

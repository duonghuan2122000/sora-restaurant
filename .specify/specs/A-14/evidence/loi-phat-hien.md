# Lỗi phát hiện khi chạy backend thật (A-14)

- **L1 (BE, chặn đăng nhập)**: sau `migrate:fresh --seed`, `POST /auth/login` trả 500: `error occurred while decoding column created_at: unexpected null` tại `app/be/src/models/user.rs:54`. Seeder `database/seeders/users.rs` (và `branches.rs`) chèn bằng SQL thô không đặt `created_at`/`updated_at`, còn model đọc `created_at` không phải `Option`. Cách vá tạm khi chụp: `UPDATE users/branches SET created_at=NOW(), updated_at=NOW() WHERE created_at IS NULL`. Đề xuất: seeder đặt `NOW()` hoặc cột có `DEFAULT CURRENT_TIMESTAMP`.
- **L2 (FE, thanh trên admin)**: ở 390 và 820 px, thanh trên admin bị vỡ: cụm nút Sáng/Tối/"Theo hệ thống" xuống dòng và bị cắt mép trên (ảnh `branch-switcher-admin-manager-390.png`, `-820.png`), nhãn vai trò bị cắt thành "Quả...", select chi nhánh cắt thành "So...". 1280 px bình thường. Không có cuộn ngang (scrollWidth = viewport).
- **L3 (FE, nhẹ)**: nút đăng xuất ở `/chon-chi-nhanh` chỉ có biểu tượng, không nhãn chữ.
- Ghi chú: 401 ở `/auth/me` trước khi đăng nhập là hành vi mong đợi. Biểu tượng Vue DevTools ở đáy ảnh là của chế độ dev, không phải lỗi giao diện.
- Giới hạn: kitchen chỉ có 1 chi nhánh trong seeder (sora-q1) nên bộ chọn KDS cần gán thêm sora-q3 bằng SQL; chưa chụp thao tác bấm đổi chi nhánh trên thanh trên.

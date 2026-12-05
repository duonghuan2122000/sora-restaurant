# Nghiên cứu: A-11

- **Quyết định**: Hộp thoại trên màn danh sách thay vì route riêng. **Lý do**: giữ bộ lọc/trang hiện tại, ít route, hợp mobile. **Khác**: route `/admin/staff/new` — thêm điều hướng, mất ngữ cảnh lọc.
- **Quyết định**: Chỉ gửi `stations` khi vai trò bếp (tạo) và khi bếp hoặc đổi sang bếp (sửa). **Lý do**: BE trả 422 "Chỉ nhân viên bếp có trạm" cho vai trò khác (A-08).
- **Quyết định**: Mật khẩu do người thao tác nhập, có ô nhập lại ở FE. **Lý do**: khớp A-09; tránh gõ sai.
- **Quyết định**: Kiểm tra phía client chỉ để phản hồi nhanh; lỗi cuối cùng theo máy chủ. **Lý do**: chốt chặn thật ở BE.

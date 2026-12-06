# Ghi chú wiki: C-06 Danh sách món của menu chung

- **Đã làm**: màn quản trị `/admin/menu/items` (chỉ Owner) hiển thị món của menu chung, lọc theo danh mục, trạng thái (Đang bán/Tạm hết/Ẩn) và tìm theo tên; chỉ đọc.
- **Dữ liệu**: dùng `GET /menu/items?category_id=&status=&q=` của C-05 (không đổi BE); danh mục lấy từ `fetchCategories` của C-02.
- **File code chính**:
  - `app/fe/src/lib/menuItems.ts` (kiểu món, nhãn trạng thái/trạm, ghép query, `fetchMenuItems`)
  - `app/fe/src/views/admin/MenuItemListView.vue` (màn danh sách, race guard theo số thứ tự yêu cầu)
  - `app/fe/src/router/admin.ts` (route `admin-menu-items`, `ownerOnly`)
  - `app/fe/src/lib/admin-nav.ts` (mục "Món ăn", `ownerOnly`)
- **Quyết định / quy tắc mới**:
  - Lọc hoàn toàn phía máy chủ; mỗi thay đổi bộ lọc tải lại, không debounce.
  - Chỉ kết quả của yêu cầu mới nhất được hiển thị.
  - Chuỗi tìm rỗng không gửi `q`; danh mục đang ẩn vẫn nằm trong bộ lọc.
  - Nhãn trạng thái/trạm đặt cố định ở FE theo mục 4.2.
- **Trang wiki nên cập nhật**: `wiki/prototype/` hoặc trang quản trị thực đơn (nếu có); `wiki/lo-trinh/` (đánh dấu C-06 hoàn tất khi PR được merge).
- **Còn thiếu**: ảnh chụp giao diện thật (T009) chưa làm; kiểm tra quyền truy cập chặn vai trò khác mới dựa vào guard chung, chưa có test riêng cho route này.

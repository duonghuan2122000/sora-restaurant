# Nghiên cứu: D-09 — QR chung chi nhánh (chỉ xem menu)

**Mã PBI**: D-09
**Ngày tạo**: 2026-12-19

- **Quyết định**: QR chung dùng đường dẫn `/m/b/<mã-chi-nhánh>`; QR chứa `origin` + đường dẫn này.
  **Lý do**: F-03 đã dùng `/m/t/:token` cho QR bàn; thêm tiền tố `b/` tránh đụng các route tĩnh `/m/cart`, `/m/confirm`, `/m/orders` và không cần token bí mật (chỉ xem menu công khai).
  **Phương án khác đã xem xét**: `/m/<mã-chi-nhánh>` một đoạn — dễ đụng mã chi nhánh trùng tên route tĩnh (`cart`, `confirm`, `orders`); thêm token bí mật cho QR chung — không cần vì không gọi món/tạo phiên.

- **Quyết định**: BE thêm endpoint công khai `GET /api/customer/branches/{code}/menu` trả `{ branch, categories }`, tái dùng `menu_cache::for_branch` (cùng dữ liệu/khóa cache với menu khách theo phiên).
  **Lý do**: menu khách hiện có (`/customer/sessions/{token}/menu`) đòi token phiên bàn; QR chung không có phiên. Dùng chung cache bảo đảm đúng giá/tình trạng và tự xóa khi menu đổi (`bump_menu_cache`).
  **Phương án khác đã xem xét**: tạo phiên ẩn cho QR chung — sinh dữ liệu rác và ảnh hưởng sơ đồ bàn; để FE gọi danh sách món quản trị — cần đăng nhập, không phù hợp khách.

- **Quyết định**: chi nhánh không tồn tại → 404 `invalid_branch_code`; chi nhánh `status != 'active'` → 409 `branch_unavailable` (giống F-02, gộp tạm đóng/ngừng).
  **Lý do**: nhất quán mã lỗi quét QR hiện có và trang "Quán đang tạm nghỉ" ở FE.
  **Phương án khác đã xem xét**: trả menu rỗng khi chi nhánh đóng — khách không biết quán tạm nghỉ.

- **Quyết định**: FE dùng lại `MenuHeader`, `CategoryBar`, `MenuItemList`, `MenuItemCard` với `:branch-open="false"` (không mở `ItemDetailSheet`, không render `CustomerFooter`); thêm nút "Tải QR chi nhánh" (PNG/SVG) trên `TableListView` cạnh "In standee A6", dùng `downloadQr` sẵn có.
  **Lý do**: tái dùng component/tiện ích hiện có, ít code mới; không có footer/nút thêm giỏ nên đáp ứng "không có nút gọi món".
  **Phương án khác đã xem xét**: nhân bản `CustomerHomeView` — lặp code; thêm chế độ vào `CustomerHomeView` — vẫn phải chuyển nhánh theo `session.current` không phù hợp QR chung.

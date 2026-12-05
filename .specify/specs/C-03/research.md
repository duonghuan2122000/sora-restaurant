# Nghiên cứu C-03

- **Quyết định**: không dùng `#[model]` ORM cho món; theo cách C-01 (`db::query!` + struct `MenuItem` thuần trong `services/menu_items.rs`).
  **Lý do**: nhất quán với `categories`, framework beta, ít rủi ro. **Khác**: `#[model]` như `User` — chưa cần quan hệ/ORM.
- **Quyết định**: tên duy nhất theo cột `name_key` (chữ thường) kiểm ở service, không unique index (xóa mềm cần dùng lại tên). Giống C-01.
- **Quyết định**: khung giờ lưu `time_from/time_to` chuỗi `HH:MM` như `categories`.
- **Quyết định**: nhãn lưu cột `labels` chuỗi phân cách dấu phẩy; trạm/trạng thái lưu chuỗi cố định (`kitchen|bar|counter`, `on_sale|sold_out|hidden`).
- **Quyết định**: tiền `big_integer().unsigned()` (VNĐ nguyên, không âm); `compare_price` nullable.
- **Quyết định**: `branch_id` nullable (null = menu chung) như `categories`; FK `category_id` -> `categories`.

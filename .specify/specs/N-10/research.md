# Nghiên cứu: N-10

## Khóa ngoại của nhật ký

- **Quyết định**: `branch_id`, `user_id` nullable, khóa ngoại `null_on_delete`.
- **Lý do**: giữ lịch sử khi xóa người dùng/chi nhánh (FR-004); thao tác cấp thương hiệu không có chi nhánh.
- **Phương án khác**: không đặt khóa ngoại (mất toàn vẹn); `cascade` (mất nhật ký — vi phạm spec).

## Thời điểm

- **Quyết định**: cột `at` timestamp mặc định thời điểm hiện tại (`use_current`), không dùng `timestamps()`; nhật ký chỉ ghi thêm nên không cần `updated_at`.

## Giá trị trước/sau

- **Quyết định**: cột JSON nullable; hàm nhận `Option<serde_json::Value>`.
- **Phương án khác**: nhận `impl Serialize` — tiện nhưng thêm generic không cần thiết; người gọi dùng `serde_json::json!`/`to_value`.

## Hình dạng hàm dùng chung

- **Quyết định**: `audit::record(AuditEntry { user_id, branch_id, action, entity, entity_id, before, after })` async, trả `laravel::Result<()>`; `AuditEntry::new(action, entity)` + builder ngắn (`.user(..)`, `.branch(..)`, `.entity_id(..)`, `.before(..)`, `.after(..)`).
- **Lý do**: nhiều trường tùy chọn, struct tránh danh sách tham số dài; chạy trên kết nối mặc định.

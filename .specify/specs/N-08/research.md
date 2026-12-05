# Nghiên cứu: N-08 — Lưu trữ thương hiệu và chi nhánh

## Giờ mở cửa & ngày nghỉ

- **Quyết định**: lưu `opening_hours` và `holidays` dưới dạng cột `json` (không ràng buộc cấu trúc ở migration).
- **Lý do**: spec (giả định) ghi rõ cấu trúc nội dung do hạng mục B-05 (`is_open`) quy định sau; N-08 chỉ cần lưu trữ, không parse.
- **Phương án khác đã xem xét**: tách bảng `opening_hours` riêng theo ngày trong tuần — bị loại vì vượt phạm vi N-08 (4 giờ) và B-05 chưa chốt cấu trúc.

## Trạng thái chi nhánh

- **Quyết định**: cột `status` dùng `enumeration("status", ["active", "paused", "closed"])`, default `"active"`.
- **Lý do**: khớp FR-005 (chỉ nhận 3 giá trị), tránh phải validate ở tầng ứng dụng cho giá trị sai ngay từ DB.
- **Phương án khác đã xem xét**: cột `string` tự do + validate ở model — bị loại vì DB không tự chặn giá trị sai, trong khi `enumeration` của schema builder hỗ trợ sẵn.

## Mã chi nhánh duy nhất

- **Quyết định**: `table.string("code").unique()`.
- **Lý do**: FR-003 yêu cầu duy nhất; B-03 (API tạo chi nhánh) sẽ cần dạng an toàn cho URL — N-08 chỉ đảm bảo duy nhất ở tầng DB, không ép định dạng slug (để B-03 quyết định validate chi tiết).
- **Phương án khác đã xem xét**: không có.

## `auto_confirm`, `ordering_enabled` mặc định

- **Quyết định**: `boolean` với `.default(false)` cho `auto_confirm`, `.default(true)` cho `ordering_enabled`.
- **Lý do**: khớp quyết định đã chốt ở `CLAUDE.md` gốc (`branches.auto_confirm = false` mặc định) và FR-004.
- **Phương án khác đã xem xét**: không có.

## Không có bản ghi `brand_settings` mặc định

- **Quyết định**: migration chỉ tạo bảng, không `INSERT` sẵn một dòng.
- **Lý do**: Giả định trong spec.md ghi rõ việc bảo đảm "chỉ một bản ghi" là của tầng nghiệp vụ (B-01), N-08 chỉ tạo nơi lưu trữ.
- **Phương án khác đã xem xét**: seed sẵn 1 dòng rỗng trong migration — bị loại vì trộn trách nhiệm migration với nghiệp vụ, và N-11 (seeder mẫu) sẽ phụ trách dữ liệu mẫu.

## Vị trí migration

- **Quyết định**: 2 file riêng `database/migrations/<ngày>_create_brand_settings_table.rs` và `..._create_branches_table.rs`, đặt thẳng trong `database/migrations/` theo quy ước đã có (xem `2026_12_05_000001_create_users_table.rs`).
- **Lý do**: khớp quy ước dự án (mỗi bảng một migration, không thư mục con); timestamp tăng dần để tránh trùng tên khi build.rs nhúng migration vào binary.
- **Phương án khác đã xem xét**: 1 migration chung cho cả hai bảng — bị loại vì không khớp quy ước "mỗi bảng = 1 migration" của các migration hiện có trong repo.

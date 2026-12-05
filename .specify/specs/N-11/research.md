# Nghiên cứu N-11

## Cách tổ chức seeder
- **Quyết định**: `#[seeder]` trong `database/seeders/`, seeder `database` (`default, without_events`) gọi `branches()` rồi `users()`.
- **Lý do**: đúng tài liệu framework (`docs/seeding.md`) và quy ước lộ trình "mỗi làn một seeder riêng, seeder tổng chỉ gọi lần lượt". Mỗi seeder chạy tối đa một lần mỗi lần `db:seed`.
- **Khác**: một seeder lớn duy nhất — bị loại vì khó mở rộng.

## Idempotent
- **Quyết định**: chi nhánh tìm theo `code`, người dùng tìm theo `email`, nếu có thì bỏ qua; `brand_settings` chỉ chèn khi bảng trống; `user_branches` kiểm tra tồn tại.
- **Lý do**: tài liệu khuyên dùng `first_or_create`/upsert; không ghi đè dữ liệu đã chỉnh.
- **Khác**: upsert ghi đè — loại vì làm mất chỉnh sửa.

## Băm mật khẩu
- **Quyết định**: `laravel::hash::make` (bcrypt) ra hash rồi lưu; mật khẩu mẫu cố định `password` ghi trong tài liệu dev.
- **Khác**: lưu thô — cấm.

## Lệnh một bước
- **Quyết định**: `cargo run -- migrate:fresh --seed` (hoặc `migrate --seed`), theo `docs/seeding.md`.

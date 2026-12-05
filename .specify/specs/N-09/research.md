# Nghiên cứu: N-09

- **Quyết định**: Thêm migration mới `alter users` thay vì sửa migration spike N-01. **Lý do**: migration đã chạy ở môi trường khác thì không được sửa. **Khác**: sửa file cũ — bị loại.
- **Quyết định**: giữ cột `password`, `remember_token` của spike. **Lý do**: `#[derive(Authenticatable)]` và test auth hiện có dùng. **Khác**: đổi tên `password_hash` — phá luồng đăng nhập.
- **Quyết định**: `email` đổi thành nullable (vẫn unique) bằng `.change()`; thêm `phone` nullable unique. **Lý do**: mục 8 cho phép phone hoặc email; MySQL unique cho phép nhiều NULL.
- **Quyết định**: `role` enumeration(owner, manager, staff, kitchen) default `staff`; `active` boolean default true.
- **Quyết định**: `user_branches` có `foreign_id` + `constrained().cascade_on_delete()`, `station` string nullable, unique (user_id, branch_id).
- **Quyết định**: model `User` thêm `phone`, `role`, `active`; `email` thành `Option<String>`; cập nhật chỗ dùng nếu biên dịch lỗi.

# Mô hình dữ liệu: A-07

Không đổi cấu trúc dữ liệu.

- `users`: `id, name, email?, phone?, password, role (owner|manager|staff|kitchen), active, timestamps`. Email và phone duy nhất (cho phép trống). Chức năng này tạo/sửa `name, email, phone, role` và đặt `password` lúc tạo.
- `user_branches`: `user_id, branch_id, station?` duy nhất theo cặp user–branch. Chức năng này thêm/xóa dòng; không đổi `station`.
- `audit_logs`: `user.create` / `user.update`, entity `user`, `entity_id`, `before`/`after` không chứa mật khẩu.

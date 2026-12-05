# Nghiên cứu: A-04 — Middleware kiểm vai trò

## 1. Cách kiểm vai trò

- **Quyết định**: một middleware `#[middleware]` có tham số `roles: &'static [Role]`, gắn vào nhóm route bằng `route.middleware(require_roles(MANAGEMENT)).group(..)`.
- **Lý do**: framework hỗ trợ sẵn middleware có tham số (docs `middleware.md`); khai báo ngay ở nhóm route đúng tiêu chí xong "khai báo vai trò được phép theo nhóm route"; slice tĩnh là `Copy` nên thỏa yêu cầu `Clone`.
- **Phương án khác**: policy (`#[policy]`) theo từng handler — hợp với quy tắc theo bản ghi (A-05 trở đi), không hợp cho khai báo theo nhóm; tạo nhiều guard — framework khuyên không.

## 2. Mã lỗi

- **Quyết định**: chưa đăng nhập → `abort 401` (bộ lỗi N-12 gán `unauthenticated`); sai vai trò → `ApiError::forbidden(..)` 403 `forbidden`.
- **Lý do**: thống nhất quy ước lỗi; FE đã xử lý 401/403.

## 3. Vai trò lạ

- **Quyết định**: `Role::parse` trả `None` cho giá trị ngoài 4 vai trò → luôn 403.
- **Lý do**: an toàn mặc định (deny by default).

## 4. Nơi áp dụng ngay

- **Quyết định**: `/uploads/presign`, `/uploads/confirm` chỉ Owner + Manager.
- **Lý do**: là nhóm route cần đăng nhập duy nhất hiện có ngoài `/auth/*`; wiki ghi "chưa phân quyền vai trò". Các làn khác chưa có route.

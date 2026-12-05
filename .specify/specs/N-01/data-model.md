# Mô hình dữ liệu: N-01

Chỉ tối thiểu cho spike; bảng `users` đầy đủ (vai trò, `active`, chi nhánh) thuộc N-09/A-01.

## users (spike)

| Cột | Kiểu | Ghi chú |
| --- | --- | --- |
| id | bigint unsigned PK | |
| name | string | |
| email | string unique | tên đăng nhập |
| password | string | băm bcrypt (`Authenticatable`), không serialize |
| remember_token | string null | theo mặc định của framework |
| created_at / updated_at | timestamp | |

Migration spike ghi chú rõ để N-09 mở rộng/thay thế (không tạo trùng bảng). Tài khoản thử tạo bằng seeder/factory trong test, không đưa vào dữ liệu thật.

## sessions

Dùng driver session của framework (test: memory; chạy thật: theo `SESSION_DRIVER`). Không thêm bảng nếu driver không yêu cầu.

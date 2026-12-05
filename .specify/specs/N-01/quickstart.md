# Quickstart N-01

1. Chạy MySQL/MariaDB, tạo DB `sora_restaurant`, cấu hình `DATABASE_URL` trong `app/be/.env`.
2. `cd app/be && cargo run -- migrate && cargo run` (http://localhost:8000).
3. Tạo tài khoản thử (seeder/lệnh spike) rồi `cd app/fe && npm run dev` (http://localhost:5173).
4. Mở trang spike trong FE: gọi `/auth/me` → 401; đăng nhập → thấy thông tin; đăng xuất → lại 401.
5. Kiểm thử tự động: `cd app/be && cargo test`; `cd app/fe && npm run test:unit`.
6. Bằng chứng: `.specify/specs/N-01/evidence/`.

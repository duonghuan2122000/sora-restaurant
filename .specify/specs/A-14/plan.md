# Kế hoạch A-14
- Không thêm/sửa code ứng dụng. Thêm ảnh vào `.specify/specs/A-06/evidence/` và ghi chú lỗi vào `.specify/specs/A-14/evidence/`.
- Môi trường: MariaDB 10.11 cài bằng apt (DB `sora_restaurant`, user `sora`/`secret`), `.env` từ `.env.example` + `key:generate`, `migrate:fresh --seed`, BE `target/debug`, FE `npx vite`.
- Chụp bằng Playwright + Google Chrome: đăng nhập thật qua form, vào `/chon-chi-nhanh`, chọn chi nhánh, chụp `/admin` (manager) và `/kds` (kitchen).
- Rủi ro: seeder thiếu created_at khiến đăng nhập 500 (xem lỗi L1); tạm vá bằng UPDATE trong DB cục bộ, không đổi code.

# Test case N-01 — xác thực cookie session cho frontend tách riêng

Môi trường: BE `http://localhost:8000` (Laravel for Rust 0.1.6, MariaDB 10.11), FE `http://localhost:5173` (Vite, Vue 3), Chrome thật (Playwright). Tài khoản thử `spike@sora.test` / `secret-pass`.

| # | Kịch bản (spec) | Input | Expected | Actual | Kết quả |
|---|---|---|---|---|---|
| 1 | KB1 chưa đăng nhập | GET `/auth/me` | 401 | 401 (`US1-1-chua-dang-nhap.png`) | PASS |
| 2 | KB3 sai mật khẩu | POST `/auth/login` sai mật khẩu | 422, không có session | 422; UI "Đăng nhập thất bại" (`US1-2-sai-mat-khau.png`) | PASS |
| 3 | KB2 đăng nhập | `/auth/csrf` → POST `/auth/login` đúng | 200 + thông tin user, `me` trả đúng user | 200; UI hiển thị "Đã đăng nhập: Spike" (`US1-3-dang-nhap.png`) | PASS |
| 4 | Biên: tải lại trang | F5 khi đã đăng nhập | vẫn đăng nhập | `GET /auth/me -> 200` (`US1-4-...png`) | PASS |
| 5 | KB4 đăng xuất | POST `/auth/logout` rồi GET `/auth/me` | 204 rồi 401 | 204; UI "Chưa đăng nhập" (`US1-5-dang-xuat.png`) | PASS |
| 6 | KB5 khác nguồn | FE 5173 gọi BE 8000 trong Chrome | không bị chặn | tất cả request thành công, log `US1-browser-e2e.log` | PASS |
| 7 | Biên: nguồn lạ | Origin `http://evil.example` | không có `access-control-allow-origin` | đúng (test `only_the_frontend_origin_is_allowed_by_cors`) | PASS |
| 8 | CSRF | POST login không có `X-XSRF-TOKEN` | 419 | 419 (`T006-curl-result.log`) | PASS |

Test tự động: `cargo test` (4 test auth + health) — `T008-result.log`; Vitest 6 test — `T011-result.log`.

Ghi chú: hết hạn phiên giữa chừng chưa kiểm thử riêng (theo cấu hình `SESSION_LIFETIME`, `me` trả 401 → store đặt `user = null`).

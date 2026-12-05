# Test case: A-03 — Đăng nhập và phiên làm việc nội bộ

Chạy: `cd app/fe && npx vitest run` → 15 file, 97 test PASS (log: `test-output.txt`). Kiểm tra thêm: `npm run build`, `npm run lint` PASS. Ảnh: `login-390-result.png`, `login-820-result.png`, `login-1280-result.png` (màn `/login`, không cuộn ngang).

| # | File | Đầu vào | Kỳ vọng | Kết quả |
|---|------|---------|---------|---------|
| 1 | auth-guard.spec | chưa đăng nhập mở `/admin`, `/kds` | về `/login?redirect=…` | PASS |
| 2 | auth-guard.spec | chưa đăng nhập mở `/m`, `/` | vào được | PASS |
| 3 | auth-guard.spec | đã đăng nhập mở `/login` | chuyển `/admin`; `redirect=/kds` → `/kds`; `//evil.com` bị bỏ | PASS |
| 4 | auth-guard.spec | lỗi mạng khi khôi phục phiên | coi như chưa đăng nhập | PASS |
| 5 | auth-guard.spec | `clear()` rồi mở `/kds` | về `/login` | PASS |
| 6 | auth-guard.spec | 401 ở `/auth/me` và `/uploads/x` | handler chỉ gọi với yêu cầu thường | PASS |
| 7 | login-view.spec | bỏ trống 2 ô | lỗi từng trường, không gửi | PASS |
| 8 | login-view.spec | sai thông tin (422) | thông báo chung, ở `/login` | PASS |
| 9 | login-view.spec | đúng thông tin, `redirect=/admin` | vào `/admin`, store có user | PASS |
| 10 | login-view.spec | bấm gửi hai lần | nút khóa, không gửi trùng | PASS |
| 11 | login-view.spec | bấm Đăng xuất | store null, về `/login` | PASS |
| 12 | auth.spec | đăng xuất khi mất mạng | store vẫn bị xóa | PASS |
| 13 | auth.spec | `init()` gọi 3 lần | chỉ 1 request `/auth/me` | PASS |
| 14 | auth.spec | `login('0901…','mk')` | body `{login, password}` | PASS |

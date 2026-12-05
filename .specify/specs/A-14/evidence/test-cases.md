# Test case A-14 (chụp bằng Playwright, backend thật)
| # | Bề mặt | Tài khoản | Độ rộng | Ảnh (trong .specify/specs/A-06/evidence/) | Kết quả |
|---|---|---|---|---|---|
| 1 | /chon-chi-nhanh | manager (2 cn) | 390/820/1280 | chon-chi-nhanh-manager-{w}.png | Hiển thị 2 chi nhánh, không cuộn ngang: PASS |
| 2 | /chon-chi-nhanh | kitchen (2 cn, gán SQL) | 390/820/1280 | chon-chi-nhanh-kitchen-{w}.png | PASS |
| 3 | BranchSwitcher admin | manager | 390/820/1280 | branch-switcher-admin-manager-{w}.png | 1280 PASS; 390, 820 vỡ thanh trên (L2) |
| 4 | BranchSwitcher KDS | kitchen | 390/820/1280 | branch-switcher-kds-kitchen-{w}.png | PASS (đã xem 390) |
| 5 | KDS | manager | 390/820/1280 | branch-switcher-kds-manager-{w}.png | chụp, chưa xem từng ảnh |

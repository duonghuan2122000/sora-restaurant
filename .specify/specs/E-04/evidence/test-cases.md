# Test case E-04 (vitest, branch-menu-view.spec.ts)
- Món có giá riêng hiện nhãn và giá hiệu lực.
- Nhập giá sai báo lỗi; giá hợp lệ gọi PUT (1, 2, 30000) và hiện nhãn.
- "Trở về giá chung" gọi DELETE và bỏ nhãn.

Không chụp ảnh giao diện (không chạy được BE trong phiên batch).
Kết quả: vitest 43 file / 303 test qua; build và lint qua.

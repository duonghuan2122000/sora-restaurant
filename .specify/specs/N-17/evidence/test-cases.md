# Test case N-17: Layout quản trị

| Mã | Input | Expected | Actual | Kết quả |
|---|---|---|---|---|
| TC-01 | Mở `/admin` | Khung hiện, mục Tổng quan nổi bật (`aria-current=page`), 6 mục chưa có route bị mờ | Đúng | PASS (admin-layout.spec.ts) |
| TC-02 | Bấm nút menu, bấm lớp phủ, bấm lại rồi nhấn Esc | Thanh bên mở rồi đóng | Đúng | PASS |
| TC-03 | Nhìn thanh trên | Có ThemeToggle | Đúng | PASS |
| TC-04 | Chụp 390 / 820 / 1280 px | 390: thanh bên ẩn + nút menu; 820 và 1280: thanh bên cố định | Đúng | PASS (`layout-390-result.png`, `layout-820-result.png`, `layout-1280-result.png`) |
| TC-05 | `npm run build`, `test:unit` (33/33), `lint` | Đều qua | Đều qua | PASS (`test-output.txt`) |

Ghi chú: hành vi tự đóng khi đổi route và khi resize >= 768px được cài đặt nhưng chưa có test riêng.

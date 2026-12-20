# Test case RT-08

| Task | Input | Expected / Actual | Kết quả |
|---|---|---|---|
| T001, T003 | Báo hết món ở chi nhánh A | đúng 1 `MenuChanged` trên `branch.A.menu` | PASS |
| T001, T003 | Owner đổi giá chung | mọi chi nhánh đang hoạt động đều được báo | PASS |
| T001, T003 | GET và ghi bị 404 | không phát | PASS |
| T002, T003 | `reopen_sold_out` | báo chi nhánh có món mở bán lại | PASS |
| T004, T005 | Nhận `.MenuChanged` | giá/Tạm hết cập nhật, giữ ô tìm; rời trang rời kênh | PASS |
| T004, T005 | Lỗi mạng / chi nhánh tạm đóng | giữ menu cũ / hiện "Quán đang tạm nghỉ" | PASS |
| E2E | BE + Reverb + Vite thật, mở `/m/b/sora-q1`, báo hết món 1, đổi giá món 2 | trang tự cập nhật không tải lại (`before.png`, `after.png`) | PASS |

## Tổng kết
- BE `cargo test` (MySQL 8): 416 pass, 0 fail. Sau đó chỉ xóa 1 import thừa và `cargo fmt`; chạy lại các file test phần menu: pass; `clippy -D warnings`, `fmt --check` qua.
- FE `vitest run`: 83 file, 520/520 pass; `npm run build`, oxlint, eslint qua.

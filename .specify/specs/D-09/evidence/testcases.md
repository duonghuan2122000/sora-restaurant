# Bằng chứng kiểm thử — D-09: QR chung chi nhánh (chỉ xem menu)

Ngày chạy: 2026-12-19. Môi trường: Windows, Rust 1.99.1, Node 24.18.0, MySQL 8 (container `mysql:8` cổng 13306, DB test `sora_restaurant_test`, DB dev `sora_d09` seed bằng `migrate:fresh --seed --force`), Vite 5173, `agent-browser` headless.

## Test case

| Mã | Task | Tên | Đầu vào | Kỳ vọng | Thực tế | Kết quả |
| --- | --- | --- | --- | --- | --- | --- |
| TC-BE-01 | T002 | `customer_branch_menu::menu_chi_xem_tra_dung_chi_nhanh_va_khong_tao_phien` | Chi nhánh `d09-q1` active; 1 món bán + 1 món ẩn; ghi đè giá 35000, hết món | 200; `branch.{id,code,name}`; danh mục "Nước"; món "Trà đào" giá 35000, `sold_out=true`, `image_url=null`; món ẩn không có; 0 bản ghi `table_sessions` | Đúng như kỳ vọng | PASS |
| TC-BE-02 | T002 | `ma_chi_nhanh_khong_ton_tai_tra_loi_rieng` | GET mã `khong-ton-tai` | 404 `invalid_branch_code` | Đúng | PASS |
| TC-BE-03 | T002 | `chi_nhanh_tam_dong_hoac_da_dong_tra_branch_unavailable` | Chi nhánh `paused` và `closed` | 409 `branch_unavailable` cả hai | Đúng | PASS |
| TC-BE-04 | T003/T004 | Gọi API thật (curl) trên BE seed | GET `/api/customer/branches/sora-q1/menu`; GET mã `khong-co` | 200 có `branch.name="Sora Quận 1"` + danh mục "Món mẫu R-00" (Phở bò/Cơm gà/Trà đá); mã sai → 404 `invalid_branch_code` | Đúng | PASS |
| TC-FE-01 | T005/T006 | `branch-menu.spec.ts` — `fetchBranchMenu` | `fetchBranchMenu('a b')` | Gọi `api('/customer/branches/a%20b/menu')` | Đúng | PASS |
| TC-FE-02 | T005/T008/T009 | Trang chỉ xem hiện menu, không có nút gọi món | Mock trả chi nhánh "Sora Quận 1", 2 danh mục, món hết | Hiện tên chi nhánh, món, nhãn "Tạm hết", "Chỉ xem thực đơn"; không có nút Thêm vào giỏ/Gọi nhân viên/Xem giỏ/Gửi đơn; không có dòng "Bàn"; bấm món không mở bảng chi tiết | Đúng | PASS |
| TC-FE-03 | T005/T009 | Tìm món bỏ dấu | Gõ "bun bo" | Còn "Bún bò Huế", ẩn "Gỏi cuốn tôm thịt" | Đúng | PASS |
| TC-FE-04 | T005/T009 | Chi nhánh tạm nghỉ | API lỗi 409 `branch_unavailable`, sau đó thành công | Tiêu đề "Quán đang tạm nghỉ"; bấm "Thử lại" hiện lại menu | Đúng | PASS |
| TC-FE-05 | T005/T009 | Mã chi nhánh không tồn tại | API lỗi 404 `invalid_branch_code` | Thông báo chứa "Mã QR không còn hiệu lực" | Đúng | PASS |
| TC-FE-06 | T005/T009 | Mất mạng | API lỗi 0 `network_error` | Thông báo "Không kết nối được", nút "Thử lại" | Đúng | PASS |
| TC-FE-07 | T007 | `qr.spec.ts` — `branchQrUrl` | `branchQrUrl('https://a.vn', 'sora-q1')` | `https://a.vn/m/b/sora-q1` | Đúng | PASS |
| TC-FE-08 | T011/T012 | `table-view.spec.ts` — tải QR chi nhánh | Bấm nút PNG/SVG ở chi nhánh `sora-q1` | `downloadQr(<origin>/m/b/sora-q1, 'chi-nhanh', 'png'|'svg')` | Đúng | PASS |
| TC-UI-01 | T015 | `agent-browser` trên BE+FE thật, 390×844 | Mở `http://localhost:5173/m/b/sora-q1` | Hiện "Sora Quận 1", ghi chú "Chỉ xem thực đơn", danh mục "Món mẫu R-00", 3 món; snapshot chỉ có nút đổi giao diện + nút danh mục; bấm tiêu đề món không mở dialog | Đúng; ảnh `evidence/result.png` | PASS |

## Kết quả chạy

### Backend

```
cargo fmt --check                         → exit 0 (không diff)
cargo clippy --all-targets -- -D warnings → exit 0 (Finished, không cảnh báo)
cargo test                                → 354 passed, 0 failed (toàn bộ)
  Running tests\customer_branch_menu.rs
  running 3 tests
  test ma_chi_nhanh_khong_ton_tai_tra_loi_rieng ... ok
  test chi_nhanh_tam_dong_hoac_da_dong_tra_branch_unavailable ... ok
  test menu_chi_xem_tra_dung_chi_nhanh_va_khong_tao_phien ... ok
  test result: ok. 3 passed; 0 failed
```

### Frontend

```
npx oxlint .    → exit 0
npx eslint .    → exit 0
npm run build   → exit 0 (✓ built in 9.69s, gồm type-check)
npx vitest run  → Test Files 74 passed (74); Tests 451 passed (451)
```

### Giao diện

Ảnh `.specify/specs/D-09/evidence/result.png` chụp bởi `agent-browser` (viewport 390×844) từ BE thật (cổng 8000, DB seed `sora_d09`) + Vite (cổng 5173), trang `/m/b/sora-q1`: có tên chi nhánh, ghi chú chỉ xem, ô tìm món, thanh danh mục, danh sách món; không có thanh dưới/giỏ hàng/nút gọi món hay gọi nhân viên.

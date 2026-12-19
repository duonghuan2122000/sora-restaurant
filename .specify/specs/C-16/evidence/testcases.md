# Bằng chứng test: Áp dụng món mới cho tất cả hoặc một số chi nhánh (C-16)

## T001–T003 (BE: service + handler + test tích hợp)

- **T001** — Unit test `services::menu_items::tests::loai_chi_nhanh_khong_duoc_chon` (trong `cargo test --lib`): `excluded_branches([1,2,3], [2]) = [1,3]`; chọn đủ → rỗng; không có chi nhánh → rỗng. Actual: khớp. **PASS**.
- **T002/T003** — Test tích hợp `app/be/tests/menu_item_branch_scope.rs` (4 test):
  1. `mac_dinh_ap_dung_tat_ca_chi_nhanh` — không gửi `branch_ids`, gửi `null`, gửi đủ mọi chi nhánh → 201, không có dòng `branch_item_overrides` nào, `effective_menu::for_branch` của mọi chi nhánh có món. Actual: khớp. **PASS**.
  2. `chi_ap_dung_cho_chi_nhanh_duoc_chon` — chi nhánh A, B; `branch_ids: [A]` → 201; menu hiệu lực A có món, B không có; `GET /branches/{B}/item-overrides` có dòng `enabled=false`; 1 audit `menu_item.create`. Actual: khớp. **PASS**.
  3. `danh_sach_chi_nhanh_sai_bi_tu_choi` — `[]`, `[A, 999999]`, `["1"]`, `"1"` → 422 có `errors.branch_ids`; số dòng `menu_items` không đổi. Actual: khớp. **PASS**.
  4. `chi_owner_duoc_tao_mon_theo_chi_nhanh` — Manager gọi `POST /menu/items` kèm `branch_ids` → 403. Actual: khớp. **PASS**.

Lệnh chạy: `cargo test --test menu_item_branch_scope -- --test-threads=1` → `test result: ok. 4 passed; 0 failed`.

Ghi chú retry môi trường (không phải lỗi code): lần chạy đầu lỗi `APP_KEY` (phải đúng 32 byte) và DB test phải là MySQL 8 riêng có quyền tạo database (dùng container `mysql:8` cổng 3307, cấp `GRANT ALL ... WITH GRANT OPTION` cho user `sora`). Sau khi chỉnh `.env.testing` (không commit) thì test chạy ổn định.

## T004–T006 (FE: lib + form + test component)

Test `app/fe/src/__tests__/menu-item-form.spec.ts` (tổng 20 test, thêm 4 test C-16):

1. **mặc định tất cả chi nhánh, không gửi branch_ids** — mở form thêm món, radio "Tất cả chi nhánh" được chọn; submit → `createMenuItem` nhận `branchIds = null` (body không có `branch_ids`). **PASS**.
2. **chọn một số chi nhánh → gửi đúng branch_ids** — chọn radio "Chỉ một số chi nhánh", tích "Sora Quận 3" (id 2); submit → `createMenuItem` nhận `[2]`. **PASS**.
3. **chọn một số chi nhánh mà không tích gì → báo lỗi, không gọi API** — submit → không gọi `createMenuItem`, hiện "Chọn ít nhất một chi nhánh.". **PASS**.
4. **sửa món không hiện mục phạm vi chi nhánh** — mount với `item` → không có `data-testid="branch-scope"`, không gọi `fetchBranchList`. **PASS**.

Lệnh chạy: `npx vitest run src/__tests__/menu-item-form.spec.ts` → `Test Files 1 passed (1)`, `Tests 20 passed (20)`.

## T007 (xác minh tổng thể + thử giao diện thật)

### Backend

```
cargo fmt --check                                 → OK
cargo clippy --all-targets -- -D warnings         → OK (không cảnh báo)
cargo test -- --test-threads=1                    → toàn bộ target ok, 0 failed
  menu_item_branch_scope                          → 4 passed; 0 failed
  menu_item_api                                   → 14 passed; 0 failed
  effective_menu                                  → 3 passed; 0 failed
  branch_item_overrides                           → 3 passed; 0 failed
  lib (gồm unit test mới)                         → 55 passed; 0 failed
```

### Frontend

```
npx vitest run        → Test Files 73 passed (73), Tests 447 passed (447)
npm run build         → ✓ built (gồm type-check)
npm run lint          → OK (oxlint + eslint, không lỗi)
```

### Giao diện thật trên trình duyệt (agent-browser, headless)

Chạy BE thật (`target/debug/sora-restaurant-be.exe serve --port 8001`, DB MySQL 8 đã `migrate:fresh --seed`) + FE dev (`npm run dev --port 5174`), đăng nhập `owner@sora.test`, mở `/admin/menu/items` → "Thêm món":

- Mục "Áp dụng cho chi nhánh" hiện đúng, mặc định radio "Tất cả chi nhánh" được chọn.
- Chọn "Chỉ một số chi nhánh" → hiện checkbox "Sora Quận 1", "Sora Quận 3".
- Nhập món "Món C-16 thử" (danh mục "Món mẫu R-00", giá 20.000đ), chỉ tích "Sora Quận 1", bấm Lưu → hiện "Đã thêm món." và món xuất hiện trong danh sách.
- Kiểm DB `sora_restaurant`: `menu_items` có id 4 "Món C-16 thử"; `branch_item_overrides` chỉ có 1 dòng cho item 4: `branch_id = 2` (Sora Quận 3), `enabled = 0`; chi nhánh 1 không có ghi đè (đang bán).

Ảnh: `.specify/specs/C-16/evidence/result.png` (form đang chọn "Chỉ một số chi nhánh" + tích Sora Quận 1 trước khi lưu).

Ghi chú: lần thử đầu cổng 5173/8000 đang do tiến trình khác của phiên song song chiếm nên dùng cổng riêng 5174/8001; sau khi kiểm xong đã dừng server/container tạm và xóa các file `.env` cục bộ không track.

# Bằng chứng kiểm thử E-09 — Khung giờ bán riêng chi nhánh: API + UI

## T005 — Test BE API khung giờ riêng + menu hiệu lực

Lệnh: `cargo test --test branch_item_hours --test effective_menu`
Kết quả: **PASS** — branch_item_hours 4/4, effective_menu 4/4.

| Test case | Input | Kỳ vọng | Thực tế |
|---|---|---|---|
| `dat_khung_gio_rieng_roi_tro_ve_chung` | PUT `{time_from:"06:00", time_to:"10:00"}` cho chi nhánh A, GET, DELETE | 200, `base_time_from=null`; chỉ A có trong danh sách; xóa xong rỗng; 2 audit `branch_item.hours` | PASS |
| `khung_gio_qua_nua_dem_va_tra_ve_gio_chung` | Món chung `06:00–10:00`, chi nhánh đặt `18:00–02:00`, trả về chung | 200 kèm base `06:00–10:00`; sau DELETE menu hiệu lực dùng lại `06:00–10:00` | PASS |
| `manager_chi_chi_nhanh_minh_va_staff_bi_chan` | Manager chi nhánh A và B; Staff | Manager A 200, Manager B 403, Staff 403 | PASS |
| `tu_choi_gio_sai_va_mon_khong_ton_tai` | `time_from:"x"`, hai đầu bằng nhau, thiếu `time_to`, món 999999 | Lần lượt 422, 422, 422, 404 | PASS |
| `khung_gio_ban_rieng_chi_nhanh` (effective_menu) | Ghi đè `time_from/time_to` cho chi nhánh A, chi nhánh B không đổi | A dùng giờ riêng (kể cả qua nửa đêm), B dùng giờ món chung/cả ngày | PASS |

## T008 — Test FE lib + màn Menu tại chi nhánh

Lệnh: `npx vitest run src/__tests__/branch-menu-view.spec.ts src/__tests__/branch-menu.spec.ts`
Kết quả: **PASS** — 2 file, 15/15 test.

| Test case | Kỳ vọng | Thực tế |
|---|---|---|
| `validateItemHours` (trong `branch-menu.spec.ts`) | Hợp lệ `06:00–10:00`, `18:00–02:00`; trùng giờ, giờ sai dạng báo lỗi | PASS |
| `hourMap` | Chỉ lấy món có đủ hai đầu giờ | PASS |
| `BranchMenuView` — khung giờ riêng | Hiện khung giờ hiệu lực `6:00–10:00` / `Cả ngày`, nhãn khung giờ riêng, chặn giờ trùng, gọi `setItemHours(1, 2, '18:00', '02:00')`, `resetItemHours(1, 1)` | PASS |

## T011 — Kiểm thử giao diện thật (headless) bằng `agent-browser`

Chạy BE (`cargo run`, MySQL riêng) + FE (`vite --port 5173`), đăng nhập `owner@sora.test` (gán tạm owner vào 2 chi nhánh trong DB test để chọn được chi nhánh), mở `/admin/menu/branch`:

1. Món "Phở bò mẫu R-00" hiện "Khung giờ: Cả ngày".
2. Bấm "Đặt khung giờ riêng", nhập `06:00`–`10:00`, bấm Lưu.
3. Kết quả: món hiện "Khung giờ: 6:00–10:00" và nhãn "Khung giờ riêng (chung: Cả ngày)"; DB `branch_item_overrides` có `(branch_id=1, item_id=1, time_from=06:00, time_to=10:00)`; `audit_logs` có `branch_item.hours` cho chi nhánh 1, món 1.
4. Ảnh: `evidence/result.png`.

## T010 — Tổng hợp kiểm tra toàn bộ

- BE: `cargo fmt --check` PASS; `cargo clippy --all-targets -- -D warnings` PASS; `cargo test` PASS — 69 test binary, 364 test qua, 0 fail.
- FE: `npm run lint` PASS; `npm run type-check` PASS; `npx vitest run` PASS — 74 test file, 458 test qua, 0 fail.
- Lưu ý môi trường: nhiều agent chạy song song dùng chung `build-dir` Cargo nên lần chạy test đầu bị ghi đè binary (404 route) / dùng chung MySQL bị quá tải kết nối; đã chạy lại với `CARGO_BUILD_BUILD_DIR` riêng và MySQL riêng, kết quả trên là lần chạy sạch.

# Bằng chứng kiểm thử K-05 — Thẻ quá ngưỡng đổi màu

Ngày: 2026-12-19

## T002/T003 — BE: đọc ngưỡng cảnh báo bếp cho màn KDS

Endpoint mới `GET /branches/{branch}/kitchen/settings` trả `{ "kitchen_alert_minutes": N }`; nhóm quyền `KITCHEN` + `require_branch` (Owner/Manager/Kitchen, đúng chi nhánh được giao). Không nới quyền cấu hình của B-07.

- Input: chi nhánh đặt `kitchen_alert_minutes = 20`.
- Expected: Bếp/Manager/Owner đọc được 20; Staff 403; Bếp chi nhánh khác 403; chưa đăng nhập 401.
- Actual: PASS — `cargo test --test kitchen_items` (8 passed; 0 failed).
  - `bep_doc_dung_nguong_canh_bao_cua_chi_nhanh` — ok
  - `nguong_canh_bao_chan_staff_khac_chi_nhanh_va_chua_dang_nhap` — ok
  - 6 test cũ của K-01/K-03 vẫn qua.

## T004/T005/T006 — FE: logic ngưỡng + đổi màu thẻ KDS

- Input: thẻ chờ 14,5 phút và 15,5 phút với ngưỡng 15; thẻ 16,5 và 20,5 phút với ngưỡng 20; lỗi đọc ngưỡng với thẻ 16,5 phút.
- Expected: thẻ dưới ngưỡng giữ màu thường; thẻ tới/vượt ngưỡng có class `sora-kds-card--alert`; lỗi đọc ngưỡng dùng mặc định 15 và vẫn hiện thẻ; gọi `fetchKitchenAlertMinutes(branchId)`.
- Actual: PASS — `npx vitest run src/__tests__/kds-board.spec.ts` (19 passed) và toàn bộ `npx vitest run`: 78 file / 499 test passed.
  - `isOverdue: tới hoặc vượt ngưỡng là quá giờ` — PASS
  - `thẻ chờ 14 phút giữ màu thường, thẻ chờ 15 phút đổi màu cảnh báo` — PASS
  - `dùng ngưỡng chi nhánh đã cấu hình thay cho mặc định` — PASS
  - `không đọc được ngưỡng thì dùng mặc định 15 phút và vẫn hiện thẻ` — PASS
  - Các test KDS cũ (`kds-board.spec.ts`, `cancel-item.spec.ts`) — PASS.

## T007 — Kiểm tra build/lint

- FE: `npm run build` PASS (có type-check), `npx oxlint .` PASS, `npx eslint .` PASS, `npx vitest run` PASS (499 test).
- BE: `cargo fmt --check` PASS, `cargo clippy --all-targets -- -D warnings` PASS, `cargo test --test kitchen_items` PASS (8 test).

## Kiểm thử giao diện bằng agent-browser (headless)

- Môi trường: BE thật (`cargo run`, DB seed + 2 phiên bàn mở có món `cooking`: B01 chờ 27 phút, B02 chờ 9 phút), FE `vite` (http://localhost:5173), đăng nhập `kitchen@sora.test` / `password`, mở `/kds`.
- Expected: thẻ B01 (quá ngưỡng 15) tô nền/viền đỏ cảnh báo, giờ chờ đỏ; thẻ B02 dưới ngưỡng giữ nền thường.
- Actual: PASS — thấy đúng B01 đỏ, B02 thường.
- Ảnh: `.specify/specs/K-05/evidence/result.png`.

## T008 — Tài liệu

- `app/fe/CLAUDE.md` (mục Màn KDS) và `docs/nghiep-vu.md` (mục cấu hình theo chi nhánh) đã cập nhật ngưỡng cảnh báo bếp cho màn KDS.
- `wiki-note.md` đã ghi; không sửa `docs/lo-trinh.md` và `wiki/` (chế độ `--batch`).

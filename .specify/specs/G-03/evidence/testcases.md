# Bằng chứng kiểm thử G-03 — Nhân viên xử lý yêu cầu

Ngày chạy: 2026-12-19. Môi trường: MySQL 8.4 tạm (`mysql:8`, cổng 3317, DB `sora_restaurant_test`) cho test BE, DB `sora_restaurant_dev` + seed cho kiểm thử giao diện.

## Test tự động BE — `app/be/tests/service_request_staff.rs`

| # | Task | Input / thao tác | Expected | Actual | Kết quả |
|---|------|------------------|----------|--------|---------|
| 1 | T005 — danh sách lọc chi nhánh/phiên đóng/thứ tự | Chi nhánh A có 2 yêu cầu (cũ 10 phút, mới 1 phút) + 1 yêu cầu phiên đã đóng; chi nhánh B có 1 yêu cầu; staff A xem danh sách | Chỉ 2 yêu cầu của A, cũ nhất trước, có `table_name`, `type`, `note`, `status`, `created_at`; bếp/chi nhánh khác → 403 | Đúng như expected | PASS |
| 2 | T005 — tiếp nhận ghi người xử lý + sơ đồ bàn | Yêu cầu `pending`; staff A bấm tiếp nhận; xem table-map; xem lại danh sách; xử lý xong; nhân viên khác thao tác lại | 200 `acknowledged`, `handled_by=uid`, `handled_at` có; table-map `calling` → không còn `calling`; danh sách còn yêu cầu `acknowledged` kèm tên người xử lý → 409 `request_resolved`/`request_not_pending`, `handled_by` không đổi | Đúng như expected | PASS |
| 3 | T005 — xử lý xong trực tiếp từ pending | Yêu cầu `pending`, staff gọi resolve | 200 `resolved`, `handled_by` ghi đúng, DB `status='resolved'` | Đúng như expected | PASS |
| 4 | T005 — chi nhánh khác / phiên đóng | Manager được giao cả 2 chi nhánh gọi nhầm chi nhánh cho yêu cầu chi nhánh kia → 404; yêu cầu thuộc phiên đã đóng → 409 `session_closed` | Đúng như expected | Đúng như expected | PASS |
| 5 | T005 — đồng thời | 2 nhân viên gọi `acknowledge` cùng lúc (`tokio::join!`) | Đúng 1 người 200, 1 người 409; `handled_by` = người thắng | Đúng như expected | PASS |

Lệnh đã chạy: `cargo test --test service_request_staff` → `5 passed; 0 failed`; `cargo test` (toàn bộ) → mọi test binary `test result: ok`, 0 failed; `cargo fmt --check` và `cargo clippy --all-targets -- -D warnings` qua.

## Test tự động FE — `app/fe/src/__tests__/service-requests.spec.ts`, `table-map.spec.ts`

| # | Task | Input / thao tác | Expected | Actual | Kết quả |
|---|------|------------------|----------|--------|---------|
| 1 | T008 — chưa chọn chi nhánh | Mount view không có `currentBranch` | Hiện "Hãy chọn chi nhánh", không gọi API | Đúng như expected | PASS |
| 2 | T008 — hiển thị danh sách | 2 yêu cầu (`need_item` có ghi chú; `acknowledged` có người xử lý) | Hiện tên bàn, nhãn loại tiếng Việt, ghi chú, trạng thái, "Đang xử lý: Lan"; chỉ yêu cầu `pending` có nút Tiếp nhận | Đúng như expected | PASS |
| 3 | T008 — tiếp nhận | Bấm Tiếp nhận | Gọi `acknowledgeServiceRequest(2, 1)` và tải lại danh sách | Đúng như expected | PASS |
| 4 | T008 — xử lý xong | Bấm Xử lý xong | Gọi `resolveServiceRequest(2, 1)`, bỏ yêu cầu khỏi danh sách | Đúng như expected | PASS |
| 5 | T008 — xung đột 409 | API trả 409 `request_not_pending` | Hiện thông báo thân thiện, tải lại danh sách | Đúng như expected | PASS |
| 6 | T008 — rỗng | Danh sách rỗng | Hiện "Chưa có yêu cầu nào cần xử lý." | Đúng như expected | PASS |
| 7 | T008 — lỗi tải | API trả 500 | Hiện lỗi + nút Thử lại; bấm thì tải lại thành công | Đúng như expected | PASS |
| 8 | T010 — nhấp nháy sơ đồ bàn | Bàn `calling` và bàn khác | Bàn calling có lớp `sora-map__table--call`, bàn khác không có | Đúng như expected | PASS |

Lệnh đã chạy: `npx vitest run` → 78 file, `499 passed (499)`; `npm run build` (gồm type-check) qua; `npx oxlint .` và `npx eslint .` qua.

## Kiểm thử giao diện thật (agent-browser headless)

- BE (`/tmp/g03-be.exe`, DB dev seed + 1 phiên mở có 2 yêu cầu `pending`) + FE (`vite` cổng 5173), đăng nhập `manager@sora.test` / `password`, chọn chi nhánh `Sora Quận 1`.
- `/admin/service-requests`: thấy 2 yêu cầu (Gọi phục vụ; Xin thêm đá/khăn/chén kèm ghi chú "Xin thêm đá và khăn giấy"), trạng thái Chờ xử lý → ảnh `result.png`.
- Bấm "Tiếp nhận" → trạng thái "Đã tiếp nhận", hiện "Đang xử lý: Quản lý"; DB `handled_by=2`.
- `/admin/table-map`: bàn "Bàn mẫu R-00" ở trạng thái Gọi nhân viên, lớp `sora-map__table sora-map__table--call`, computed `animation-name: sora-map-blink-...` → ảnh `table-map.png`.
- Bấm "Xử lý xong" cả 2 yêu cầu → màn hiện "Chưa có yêu cầu nào cần xử lý."; DB cả 2 `status='resolved'`, `handled_by=2`, `handled_at` có giá trị.

Ảnh: `result.png` (danh sách yêu cầu), `table-map.png` (bàn nhấp nháy trạng thái Gọi nhân viên).

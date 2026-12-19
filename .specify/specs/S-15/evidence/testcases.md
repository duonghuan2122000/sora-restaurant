# Bằng chứng kiểm thử S-15 — Thêm món hộ khách

Ngày chạy: 2026-12-19. Môi trường: MySQL 8.4 tạm (`mysql:8`, cổng 3307, DB `sora_restaurant_test`) vì MariaDB local cổng 3306 trả lỗi xác thực `auth_gssapi_client` không tương thích sqlx; CI dùng MySQL 8.

## Test tự động BE — `app/be/tests/staff_order.rs`

| # | Task | Input / thao tác | Expected | Actual | Kết quả |
|---|------|------------------|----------|--------|---------|
| 1 | T004 — tạo lượt `source=staff` | Staff chi nhánh A, phiên mở, gửi 2× Phở 30.000đ, ghi chú "ít cay" | 201, `status=pending`, `replayed=false`; DB `order_batches.source='staff'`, `session_id` đúng; item snapshot `Phở`, 30.000đ × 2, tổng 60.000đ, note "ít cay" | Đúng như expected | PASS |
| 2 | T004 — idempotency | Gửi lại cùng `idempotency_key` lần 2 | 200, `replayed=true`; chỉ 1 lượt trong DB | Đúng như expected | PASS |
| 3 | T004 — auto_confirm + ordering_enabled | Chi nhánh `auto_confirm=true`, `ordering_enabled=0`; manager gửi 1 món | 201, `status=confirmed` (không chặn bởi `ordering_enabled`) | Đúng như expected | PASS |
| 4 | T004 — phân quyền & trạng thái phiên | Gửi vào phiên chi nhánh khác (cùng branch path) → 404; gọi branch không được giao → 403; kitchen gọi → 403; phiên đã đóng → 409 `session_closed` | 404 / 403 / 403 / 409 `session_closed` | Đúng như expected | PASS |
| 5 | T004 — lỗi dòng & giới hạn | 51 dòng → 422 `invalid_line_count`; `seen_price` lệch → 422 `errors.line_1[0]=price_changed:25000:30000`; món `sold_out` → 422 `errors.line_0[0]=sold_out`; không tạo lượt nào | Đúng như expected | Đúng như expected | PASS |

Kết quả chạy: `cargo test --test staff_order` → `5 passed; 0 failed`.

## Test hồi quy BE

- `cargo fmt --check`: qua.
- `cargo clippy --all-targets -- -D warnings`: qua (không cảnh báo).
- `cargo test` (toàn bộ): 71 test binary `test result: ok`, 0 failed (bao gồm `order_submit` của H-03 dùng chung helper).

## Test tự động FE — `app/fe/src/__tests__/session-order.spec.ts`, `table-move.spec.ts`

| # | Task | Input / thao tác | Expected | Actual | Kết quả |
|---|------|------------------|----------|--------|---------|
| 1 | T008 — chưa chọn chi nhánh | Mount màn không có `currentBranch` | Hiện "chọn chi nhánh", không gọi API menu | Đúng như expected | PASS |
| 2 | T008 — gửi thành công | Menu mock Q1, thêm 2× Gỏi cuốn 45.000đ vào giỏ (store F), bấm Gửi món | `submitStaffOrder(2, 10, key, lines)` được gọi; tổng 90.000đ; giỏ xóa; hiện "Đã gửi món hộ khách" | Đúng như expected | PASS |
| 3 | T008 — lỗi 422 theo dòng | Server trả `errors.line_0=[sold_out]` | Hiện "hết", giữ giỏ, nút Gửi bị khóa; bấm Bỏ món thì xóa dòng | Đúng như expected | PASS |
| 4 | T008 — lỗi 409 phiên đóng | Server trả 409 `session_closed` | Hiện thông báo server, giữ giỏ | Đúng như expected | PASS |
| 5 | T008 — nút từ sơ đồ bàn | 4 bàn (2 trống, 1 có khách, 1 gọi NV) | 2 nút `add-items`; bấm mở route `admin-session-order` với `id=10` | Đúng như expected | PASS |

Kết quả chạy: `npx vitest run` → 75 test files, `465 passed (465)`; `npm run build` qua (gồm type-check); `npx oxlint .` và `npx eslint .` qua.

## Kiểm thử giao diện thật (agent-browser headless)

- BE (`cargo run`, DB dev `sora_restaurant_dev`, seed mẫu) + FE (`npm run dev`), đăng nhập `manager@sora.test` chọn chi nhánh `Sora Quận 1`.
- `/admin/table-map` → bấm "Mở bàn" (S-14) → bàn có nút "Thêm món" → mở `/admin/sessions/58/order`.
- Chọn "Phở bò mẫu R-00", số lượng 2, ghi chú "ít cay", "Thêm vào giỏ" → giỏ hiện dòng, tổng; bấm "Gửi món" → hiện "Đã gửi món hộ khách. Lượt gọi đã vào danh sách chờ xác nhận.", giỏ trống.
- Kiểm DB: `order_batches.id=58` có `session_id=58, source='staff', status='pending'`; `order_items` ghi `Phở bò mẫu R-00`, 55.000đ × 2, ghi chú "ít cay", `line_total=110000`.
- Ảnh: `cart.png` (giỏ trước khi gửi), `result.png` (sau khi gửi thành công).

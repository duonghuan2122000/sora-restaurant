# Bằng chứng kiểm thử RT-06 — Kênh `session.{token}`: trạng thái món

Ngày chạy: 2026-12-19. Môi trường: MySQL 8.4 trong container riêng (`sora-mysql-test-rt06`, cổng 3321) cho test BE, DB `sora_restaurant` + seed cho kiểm thử giao diện; API + Reverb (`reverb:start`) + Vite dev cổng 5173 chạy thật trên máy.

## Test tự động BE — `app/be/tests/session_realtime.rs`

| # | Task | Input / thao tác | Expected | Actual | Kết quả |
|---|------|------------------|----------|--------|---------|
| 1 | T007 — xác nhận lượt gọi | Staff gọi `POST /branches/{branch}/order-batches/{batch}/confirm` với 1 món `pending` | 1 sự kiện `OrderItemStatusChanged` trên kênh `session.{token}`, payload `item_id`, `batch_id`, `status="cooking"`, `cancel_reason=null`, không có `session_token` | Đúng như expected | PASS |
| 2 | T007 — bếp xong/hoàn tác/phục vụ | Staff xác nhận → Kitchen `ready` → `undo` → `ready` → Staff `serve` | 5 sự kiện đúng kênh `session.{token}` với trạng thái lần lượt `cooking, ready, cooking, ready, served` | Đúng như expected | PASS |
| 3 | T007 — nhân viên hủy món chờ | Staff `POST /branches/{branch}/order-items/{id}/cancel` kèm lý do "Hết món" | 1 sự kiện `status="cancelled"`, `cancel_reason="Hết món"` | Đúng như expected | PASS |
| 4 | T007 — Manager hủy món đang làm | Staff xác nhận → Manager hủy món `cooking` với lý do "Làm sai" | Sự kiện thứ 2 `status="cancelled"`, `cancel_reason="Làm sai"` | Đúng như expected | PASS |
| 5 | T007 — khách tự hủy món | `POST /api/customer/sessions/{token}/items/{id}/cancel` không đăng nhập | 1 sự kiện `status="cancelled"`, `cancel_reason="Khách tự hủy"` | Đúng như expected | PASS |
| 6 | T007 — thao tác lỗi không phát | Xác nhận lần 2 (409), Staff hủy món đang làm (403), khách hủy món đã xác nhận (409) | Chỉ 1 sự kiện từ lần xác nhận đầu; các thao tác lỗi không phát sự kiện | Đúng như expected | PASS |

Lệnh đã chạy: `cargo test --test session_realtime` → `6 passed; 0 failed`; `cargo fmt --check`, `cargo clippy --all-targets -- -D warnings` qua. Toàn bộ `cargo test --no-fail-fast` → 73 test binary, `396 passed; 0 failed` (log `cargo-test.log`).

## Test tự động FE — `app/fe/src/__tests__/orders-view.spec.ts`

| # | Task | Input / thao tác | Expected | Actual | Kết quả |
|---|------|------------------|----------|--------|---------|
| 1 | T008 — nghe kênh + cập nhật món | Mount `OrdersView` (token `tok`, 2 món `pending`, tổng 80.000); bật sự kiện `OrderItemStatusChanged` món 1 → `cooking`; món 2 → `cancelled` kèm lý do; lặp lại sự kiện hủy món 2 | `echo.channel('session.tok')`; món 1 "Đang làm", nút Hủy còn 1; món 2 "Đã hủy" + lý do, tổng còn 50.000, không còn nút Hủy; sự kiện lặp vẫn 50.000 | Đúng như expected | PASS |
| 2 | T008 — món lạ + rời kênh | Sự kiện cho `item_id=999`; gọi `unmount()` | Trạng thái/tổng không đổi; `leaveChannel('session.tok')` được gọi | Đúng như expected | PASS |
| 3 | T008 — mất kết nối + đồng bộ lại | `state_change` `unavailable` rồi `connected` | Hiện "Mất kết nối"; khi nối lại tự gọi tải lại đơn (1 lần), banner ẩn | Đúng như expected | PASS |

Lệnh đã chạy: `npx vitest run` → `78 file, 502 passed (502)`; `npm run build` (gồm type-check) qua; `npx oxlint .` và `npx eslint .` qua. Log: `vitest.log`, `build.log`, `oxlint.log`, `eslint.log`.

## Kiểm thử giao diện thật (agent-browser headless)

- BE (`cargo build` → `sora-restaurant-be.exe`, DB `sora_restaurant` đã `migrate:fresh --seed`, cổng 8000) + Reverb (`reverb:start`, cổng 8080, `BROADCAST_CONNECTION=reverb`) + FE (`vite` cổng 5173).
- Quét QR bàn mẫu (`/m/t/LyBetqZJvm8Yi5PewBILqtso` → phiên mở `Wq7ulU2iVOFLOze3pgyDd3bp`), gửi 1 lượt gọi 1 món "Phở bò mẫu R-00" (trạng thái Chờ xác nhận, tổng 55.000 đ).
- Mở `/m/orders`: thấy "Chờ xác nhận" + nút "Hủy" + tổng 55.000 đ.
- Đăng nhập `staff@sora.test` / `password` qua API, gọi `POST /api/branches/1/order-batches/58/confirm`: trang đơn đổi ngay sang "Đang làm", nút "Hủy" biến mất, tổng giữ 55.000 đ — **không có thêm request `GET /api/customer/sessions/.../orders`** trong log API (cập nhật từ WebSocket, không tải lại trang) → ảnh `result.png`.
- Đã dọn tiến trình dev và container MySQL sau khi kiểm thử.

Ảnh: `result.png` (trang "Đơn của bàn" sau khi nhân viên xác nhận, cập nhật realtime sang "Đang làm").

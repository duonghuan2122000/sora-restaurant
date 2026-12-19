# Bằng chứng kiểm thử H-08 — Khách tự hủy món Chờ xác nhận

## Test tự động BE (`app/be/tests/cancel_order_item.rs`)

| Task | Kịch bản | Input | Kỳ vọng | Thực tế | Kết quả |
|---|---|---|---|---|---|
| T002 | Hủy món Chờ xác nhận thành công | Phiên mở, lượt `pending`, 2 món `pending`; POST cancel món 2000đ | 200 `{id,status:"cancelled",cancel_reason:"Khách tự hủy"}`; DB có `cancelled_at`, `cancelled_by=NULL`; tổng còn 1000; có `audit_logs` (`order_item.cancel`, `user_id=NULL`, `branch_id` của phiên) | Đúng kỳ vọng | PASS |
| T002 | Từ Đang làm trở đi bị chặn | Món `cooking`/`ready`/`served`/`cancelled` | 409 `item_not_cancellable`, trạng thái không đổi | Đúng kỳ vọng | PASS |
| T002 | Lượt gọi đã xác nhận (`auto_confirm`) | Lượt `confirmed`, món còn `pending` | 409 `item_not_cancellable`, món vẫn `pending` | Đúng kỳ vọng | PASS |
| T002 | Cách ly phiên / sai token | Token A hủy món phiên B; token không tồn tại | 404 `item_not_found` (món B không đổi); 404 `invalid_session_token` | Đúng kỳ vọng | PASS |
| T002 | Phiên đã đóng | Phiên `closed` | 409 `session_closed` | Đúng kỳ vọng | PASS |

Log tổng hợp `cargo test` (gồm 69 binary test, 364 test): xem `be-checks.log`.
Kết quả: `cargo fmt --check` OK, `cargo clippy --all-targets -- -D warnings` OK, `cargo test` 364 passed / 0 failed (trong đó `cancel_order_item`: 5 passed).

## Test tự động FE (`app/fe/src/__tests__/orders-view.spec.ts`)

| Task | Kịch bản | Input | Kỳ vọng | Thực tế | Kết quả |
|---|---|---|---|---|---|
| T008 | Nút Hủy chỉ hiện với món Chờ xác nhận; bấm hủy tải lại | 1 món `pending`, 1 món `cooking`; bấm Hủy | Chỉ 1 nút Hủy; gọi `cancelOrderItem('tok',1)`; tải lại; hiện "Đã hủy món."; trạng thái `["Đã hủy","Đang làm"]`; tổng 50.000; mất nút Hủy | Đúng kỳ vọng | PASS |
| T008 | Bị từ chối 409 khi món vừa được xác nhận | `cancelOrderItem` ném `ApiError(409, code item_not_cancellable)` | Hiện thông báo lỗi; tải lại; món thành "Đang làm"; mất nút Hủy | Đúng kỳ vọng | PASS |

Log tổng hợp: xem `fe-checks.log`. `npm run build` OK; `vitest` 74 file / 457 test qua; `npm run lint` (oxlint + eslint) sạch.

## Kiểm thử giao diện thật (agent-browser headless)

- Dựng BE thật (`cargo run -- serve`, DB MySQL 8 migrate + seed) và FE (`npm run dev`), tạo phiên + gửi đơn 2 món Chờ xác nhận qua API.
- Mở `/m/orders` với phiên đó: snapshot hiện 2 nút "Hủy" (đúng cho món `pending`).
- Bấm "Hủy" món thứ nhất: UI hiện "Đã hủy món.", món chuyển "Đã hủy" kèm lý do "Khách tự hủy", nút Hủy biến mất, tổng giảm từ 165.000 đ còn 110.000 đ.
- Ảnh đại diện: `result.png` (cùng thư mục).

# Test case RT-05 — Sự kiện đã xác nhận / hủy món → KDS

Môi trường: backend `cargo test` với MySQL test riêng (container `sora-mysql-test-rt05`, DB `sora_restaurant_test`); frontend Vitest (jsdom) mock Echo/API. Không chụp ảnh giao diện/không chạy trình duyệt: hạng mục không thêm UI mới (chỉ nghe sự kiện và tải lại bảng KDS hiện có), hành vi xác minh bằng test mount `KdsBoardView` + `broadcast::fake()`; kết nối Reverb thật đã kiểm ở N-03/N-04/N-05/RT-01.

## Backend — `app/be/tests/kitchen_events.rs`

| Mã | Mô tả | Input → Expected | Kết quả |
|---|---|---|---|
| TC-BE-01 | Xác nhận lượt gọi phát sự kiện | Staff xác nhận lượt `pending` → 200; phát `OrderBatchConfirmed` trên `private-branch.{id}.kitchen`, payload `branch_id`, `batch_id` | Qua |
| TC-BE-02 | Xác nhận thất bại không phát | Kitchen xác nhận → 403 (không phát); Staff xác nhận lần 2 → 409 (không phát thêm), tổng 1 sự kiện | Qua |
| TC-BE-03 | Tự động xác nhận | Chi nhánh `auto_confirm=true`, khách gửi đơn → 201, phát 1 `OrderBatchConfirmed`; gửi lại cùng khóa idempotency → 200, không phát lại | Qua |
| TC-BE-04 | Đơn chờ xác nhận | Chi nhánh `auto_confirm=false`, khách gửi đơn → 201, không phát `OrderBatchConfirmed` | Qua |
| TC-BE-05 | Hủy món Đang làm | Manager hủy món `cooking` kèm lý do → 200; phát `OrderItemCancelled` trên `private-branch.{id}.kitchen` với `branch_id`, `batch_id`, `item_id` | Qua |
| TC-BE-06 | Hủy món thất bại không phát | Staff hủy món Đang làm → 403; Manager thiếu lý do → 422; không phát `OrderItemCancelled` | Qua |
| TC-BE-07 | Khách tự hủy món Chờ xác nhận | `POST /api/customer/sessions/{token}/items/{id}/cancel` → 200; phát `OrderItemCancelled` đúng chi nhánh/lượt/món | Qua |

## Frontend — `app/fe/src/__tests__/kds-realtime.spec.ts` (+ `kds-board.spec.ts`, `cancel-item.spec.ts`)

| Mã | Mô tả | Input → Expected | Kết quả |
|---|---|---|---|
| TC-FE-01 | Đăng ký kênh bếp | `subscribeKitchen(echo, 7, onChange)` → `private('branch.7.kitchen')`, listen `.OrderBatchConfirmed`, `.OrderItemCancelled`; hủy → `leaveChannel('private-branch.7.kitchen')` | Qua |
| TC-FE-02 | Nhận sự kiện xác nhận | KDS đang mở chi nhánh 2; callback `OrderBatchConfirmed` → gọi lại `fetchKitchenItems`, thẻ mới hiện trên bảng | Qua |
| TC-FE-03 | Nhận sự kiện hủy | Callback `OrderItemCancelled` → gọi lại `fetchKitchenItems` đúng trạm đang chọn, thẻ món đã hủy biến mất | Qua |
| TC-FE-04 | Đổi chi nhánh | `selectBranch(3)` → rời `private-branch.2.kitchen`, nghe `branch.3.kitchen`, tải lại theo chi nhánh 3 | Qua |
| TC-FE-05 | Rời trang | `unmount()` → rời `private-branch.{id}.kitchen` | Qua |
| TC-FE-06 | Mất kết nối | Pusher báo `unavailable` → banner "Mất kết nối" hiện; `connected` → ẩn | Qua |
| TC-FE-07 | Hồi quy KDS | Test `kds-board.spec.ts` (K-02/K-04/K-05/K-06) và `cancel-item.spec.ts` (S-05/S-06) vẫn qua sau khi KDS dùng `useEcho` | Qua |

## Tổng kết lệnh kiểm tra

Backend (`app/be`, 2026-12-19):

- `cargo fmt --check`: qua (không diff).
- `cargo clippy --all-targets -- -D warnings`: qua (0 cảnh báo).
- `cargo test`: **73 binary test ok, 397 test qua, 0 fail** (gồm `kitchen_events`: 7/7).

Frontend (`app/fe`, 2026-12-19):

- `npx vitest run`: **79 file / 503 test qua, 0 fail**.
- `npm run build` (gồm `vue-tsc`): qua, build xong trong 2.35s.
- `npx eslint .` và `npx oxlint .` (không `--fix`): qua, 0 lỗi.

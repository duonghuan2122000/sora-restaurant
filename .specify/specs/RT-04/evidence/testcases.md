# Test case RT-04 — Sự kiện lượt gọi mới → màn nhân viên

## T001–T003 — BE: phát sự kiện `order.batch.created`

Test: `app/be/tests/order_broadcast.rs` (4 test, dùng `broadcast::fake()`). Log: `be-test.log`.

| # | Kịch bản | Input | Kỳ vọng | Thực tế | Kết quả |
|---|----------|-------|---------|---------|---------|
| 1 | Tạo lượt chờ xác nhận (khách) phát sự kiện đúng kênh + dữ liệu | POST `/api/customer/sessions/{token}/orders`, chi nhánh `auto_confirm=false`, 2 × Phở | Event `order.batch.created`, kênh `private-branch.{id}.service`, payload `{batch_id, session_id, table_name:"B1", source:"guest"}`, phát ngay (`queued=false`) | Đúng | PASS |
| 2 | Gửi lại trùng khóa idempotency không phát thêm | POST lần 2 cùng `idempotency_key` | Trả 200 `replayed=true`; event chỉ phát 1 lần | Đúng | PASS |
| 3 | Chi nhánh tự động xác nhận không phát | `auto_confirm=true` | Trả 201 `status=confirmed`; không có event `OrderBatchCreated` | Đúng | PASS |
| 4 | Gửi đơn lỗi (giá đổi) không phát | `seen_price=1` (giá thật 30000) | Trả 422; không phát event nào | Đúng | PASS |

## T005–T006 — FE: màn "Đơn chờ xác nhận" nghe kênh chi nhánh

Test: `app/fe/src/__tests__/pending-batches-realtime.spec.ts` (5 test, mock `@/lib/echo`), hồi quy `pending-batches.spec.ts`, `cancel-item.spec.ts`. Log: `fe-vitest.log`, `fe-vitest-realtime.log`.

| # | Kịch bản | Input | Kỳ vọng | Thực tế | Kết quả |
|---|----------|-------|---------|---------|---------|
| 1 | Nhận thông báo lượt gọi mới thì tải lại danh sách | Bắn `.order.batch.created` trên `branch.2.service` | Gọi lại `fetchPendingBatches(2)`, hiện lượt mới B02 | Đúng | PASS |
| 2 | Đổi chi nhánh thì rời kênh cũ, nghe kênh mới | `selectBranch(3)` sau khi mở ở chi nhánh 2 | `leaveChannel('branch.2.service')`, tải chi nhánh 3, nghe `branch.3.service`; sự kiện kênh cũ bị bỏ qua | Đúng | PASS |
| 3 | Rời trang thì rời kênh, không tải thêm | Mount rồi unmount | `leaveChannel('branch.2.service')`; sự kiện sau đó không gây gọi API | Đúng | PASS |
| 4 | Chưa chọn chi nhánh (owner nhiều chi nhánh) thì không nghe kênh nào | `currentBranch = null` | Không đăng ký kênh, không gọi API | Đúng | PASS |
| 5 | Mất kết nối hiện banner, nối lại tải lại (BR-12) | `state_change`: `unavailable` → `connected` | Hiện "Mất kết nối" rồi ẩn; gọi lại `fetchPendingBatches(2)` và hiện lượt mới | Đúng | PASS |

## Kết quả chạy kiểm tra (trích log tổng kết)

- **BE**: `cargo fmt --check` = 0 (`be-fmt.log`), `cargo clippy --all-targets -- -D warnings` = 0 (`be-clippy.log`), `cargo test` = 0 — 394 test đạt, 0 lỗi (`be-test.log`, gồm 4 test `order_broadcast`).
- **FE**: `npx vitest run` — 79 file, 504 test đạt (`fe-vitest.log`); `npx vue-tsc --build` = 0 (`fe-vue-tsc.log`); `npm run build` = 0 (`fe-build.log`); `npx oxlint .` = 0 (`fe-oxlint.log`); `npx eslint .` = 0 (`fe-eslint.log`).

## Kiểm thử giao diện trên trình duyệt

Không chạy `agent-browser` cho hạng mục này: RT-04 không thêm màn hình hay thành phần giao diện mới (chỉ thêm hành vi tự cập nhật danh sách sẵn có của S-02 và dùng lại `ConnectionBanner` của RT-03). Hành vi realtime được kiểm bằng test component (mock Echo, bảng trên) và test BE `broadcast::fake()`; dựng trọn bộ Reverb + queue worker + MySQL + BE + FE chỉ để chụp lại giao diện cũ không mang thêm thông tin. Không có `result.png`.

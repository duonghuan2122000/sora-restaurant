# Kế hoạch triển khai: Thêm món hộ khách

**Mã PBI**: S-15
**Liên kết spec**: .specify/specs/S-15/spec.md
**Ngày tạo**: 2026-12-19

## Ngữ cảnh kỹ thuật

| Hạng mục | Giá trị |
|---|---|
| Ngôn ngữ / Runtime | Rust (Laravel for Rust 0.1.6) + Vue 3 / TypeScript |
| Lưu trữ dữ liệu | MySQL/MariaDB (`order_batches.source = 'staff'`) |
| Kiểm thử | `cargo test` (BE), Vitest (FE) |

## Thiết kế

- BE: `app/be/src/http/handlers/orders.rs` — tách phần định giá + tạo lượt gọi dùng chung `create_batch`; thêm `staff_create` cho `POST /branches/{branch}/sessions/{id}/orders` (nhóm SERVICE + `require_branch` ở `app/be/src/routes/web.rs`). Kiểm phiên thuộc chi nhánh + `open`, idempotency như khách, ghi `source = 'staff'`, không rate limit / không chặn `ordering_enabled`, áp dụng `auto_confirm`.
- FE: `app/fe/src/lib/tableOrders.ts` (`submitStaffOrder`); màn `app/fe/src/views/admin/SessionOrderView.vue` dùng lại `fetchBranchMenu` (E-11/D-09) + `CategoryBar`, `MenuItemList`, `ItemDetailSheet`, `useCartStore`, `parseLineIssues`; route `/admin/sessions/:id/order` trong `router/admin.ts`; nút "Thêm món" trên bàn có phiên ở `TableMapView.vue`.
- Test: `app/be/tests/staff_order.rs`, `app/fe/src/__tests__/session-order.spec.ts`, bổ sung `table-move.spec.ts`.

## Rủi ro & BR liên quan

- Refactor `orders::create` dùng chung ảnh hưởng H-03 → chạy lại test `order_submit`.
- BR-01/02/03/08/17 giữ nguyên qua `price_cart` + idempotency + giới hạn 50 dòng.
- FE dùng chung giỏ `sora-cart` (localStorage) với màn khách; trên thiết bị nhân viên không dùng màn khách, và giỏ được xóa sau khi gửi thành công.
- Menu hiệu lực hiện chưa có biến thể/topping (E-11); màn dùng lại nguyên trạng menu đó, biến thể/topping sẽ tự có khi E-11 bổ sung.

# Kế hoạch H-08 — Khách tự hủy món Chờ xác nhận

**Liên kết spec**: `.specify/specs/H-08/spec.md`

## File thêm/sửa

- BE: `app/be/src/http/handlers/orders.rs` — thêm handler `cancel_item`; `app/be/src/routes/api/orders.rs` — đăng ký `POST /customer/sessions/{token}/items/{id}/cancel`.
- BE test: `app/be/tests/cancel_order_item.rs`.
- FE: `app/fe/src/lib/orders.ts` — thêm `cancelOrderItem(token, itemId)`; `app/fe/src/views/customer/OrdersView.vue` — nút Hủy cho món `pending`, gọi API, tải lại, hiện lỗi.
- FE test: `app/fe/src/__tests__/orders-view.spec.ts`.

## Quyết định kỹ thuật

- Một route POST duy nhất, token phiên xác định phiên (như H-06/G-01); `id` là `order_items.id`.
- Transaction khóa dòng (`SELECT ... FOR UPDATE` join `order_batches` + `table_sessions`) để chống hủy/xác nhận đồng thời.
- Điều kiện hủy: phiên `open`, lượt gọi `pending`, món `pending`. Sai token → 404 `invalid_session_token`; phiên đóng → 409 `session_closed`; món không thuộc phiên → 404 `item_not_found`; trạng thái khác → 409 `item_not_cancellable`.
- Ghi `status='cancelled'`, `cancel_reason='Khách tự hủy'`, `cancelled_at=NOW()`, `cancelled_by` để NULL; ghi `audit_logs` (`order_item.cancel`, entity `order_item`, branch, before/after, user NULL).
- Không đổi trạng thái `order_batches`; không đụng luồng nhân viên (S-05).
- FE: nút chỉ hiện khi `i.status === 'pending'`; bấm là gọi ngay (không hộp thoại, theo prototype); thành công thì tải lại `fetchSessionOrders`; lỗi thì hiện thông báo và tải lại trạng thái thật.

## Rủi ro & BR liên quan

- BR-09/nguyên tắc chung: mọi hủy món có dấu vết — đảm bảo `cancel_reason` + `cancelled_at` + `audit_logs`.
- BR-15/lộ dữ liệu phiên khác: mọi truy vấn lọc theo `session_id` lấy từ token.
- `auto_confirm`: H-03 tạo món vẫn `pending` dù lượt gọi `confirmed` — phải kiểm thêm `b.status = 'pending'` để không cho hủy món đã xuống bếp.
- Chạy đồng thời với S-01 confirm: khóa dòng đảm bảo một bên thắng.

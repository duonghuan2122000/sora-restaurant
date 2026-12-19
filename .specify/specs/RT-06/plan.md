# Kế hoạch triển khai: Kênh `session.{token}` — trạng thái món

**Mã PBI**: RT-06
**Liên kết spec**: .specify/specs/RT-06/spec.md
**Ngày tạo**: 2026-12-19

## Ngữ cảnh kỹ thuật

| Hạng mục | Giá trị |
|---|---|
| Ngôn ngữ / Runtime | Rust 1.99 (`laravel-rust =0.1.6`), Vue 3 + TypeScript (Vite) |
| Framework / Thư viện chính | Laravel for Rust (event broadcasting Reverb), Laravel Echo + pusher-js |
| Lưu trữ dữ liệu | MySQL 8 — không thêm bảng/cột |
| Kiểm thử | `cargo test` (MySQL test DB), Vitest + `@vue/test-utils` |
| Nền tảng triển khai | API + Reverb + (DB queue); sự kiện `immediately` không cần worker |
| Ràng buộc hiệu năng | Khách thấy trạng thái mới < 2 giây sau thao tác |
| Ràng buộc khác | Kênh công khai `session.{token}`; token không nằm trong payload; không đổi API hiện có |

## Kiểm tra theo hiến pháp dự án

Không có `.specify/memory/constitution.md`; tuân theo quyết định đã chốt trong `CLAUDE.md` (giá/tiền, không thanh toán, tiếng Việt, BEM `sora-`).

## Giai đoạn 0 — Kết quả nghiên cứu

Xem `research.md`: một event `OrderItemStatusChanged` phát `immediately` lên `session.{session_token}` sau commit; phát ở 5 điểm đổi trạng thái món; FE cập nhật tại chỗ qua `applyItemStatus` idempotent + banner mất kết nối + đồng bộ lại.

## Giai đoạn 1 — Thiết kế

- Mô hình dữ liệu: không đổi (`order_items.status` hiện có).
- Sự kiện: `OrderItemStatusChanged { item_id, batch_id, status, cancel_reason, pub(crate) session_token }`, tên trần `OrderItemStatusChanged`.
- Hợp đồng FE: nghe `.OrderItemStatusChanged` trên kênh `session.{token}`; payload `{item_id, batch_id, status, cancel_reason}`.

## Cấu trúc dự án dự kiến

```text
app/be/src/events.rs                      # thêm OrderItemStatusChanged
app/be/src/http/handlers/service_batches.rs  # confirm, cancel, serve
app/be/src/http/handlers/kitchen_items.rs    # move_items (ready, batch_ready, undo)
app/be/src/http/handlers/orders.rs           # cancel_item (khách)
app/be/tests/session_realtime.rs             # test broadcast (mới)
app/fe/src/lib/orders.ts                     # applyItemStatus + kiểu payload
app/fe/src/views/customer/OrdersView.vue     # subscribe, banner, resync
app/fe/src/__tests__/orders-view.spec.ts     # test cập nhật realtime
```

## Rủi ro & ngoại lệ có lý do

- BR-12: mất kết nối → banner + `useResyncOnReconnect(load)`; sự kiện lỡ được bù khi tải lại.
- Sự kiện trùng/lặp: `applyItemStatus` chỉ trừ tổng khi món trước đó chưa `cancelled`.
- Hủy hàng loạt khi đóng bàn thuộc RT-07 (trang chuyển "Cảm ơn" qua sự kiện đóng bàn).

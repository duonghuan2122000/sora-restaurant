---
title: Xử lý đơn & màn hình bếp (KDS)
date: 2026-12-19
tags: [nghiep-vu, don, kds, bep]
sources: [docs/nghiep-vu.md#6-xử-lý-đơn, .specify/specs/H-08/wiki-note.md, .specify/specs/S-05/wiki-note.md, .specify/specs/S-06/wiki-note.md, .specify/specs/S-10/wiki-note.md, .specify/specs/S-15/wiki-note.md, .specify/specs/K-04/wiki-note.md, .specify/specs/K-05/wiki-note.md, .specify/specs/G-03/wiki-note.md, .specify/specs/RT-04/wiki-note.md, .specify/specs/RT-05/wiki-note.md, .specify/specs/RT-06/wiki-note.md]
---

# Xử lý đơn & màn hình bếp (KDS)

Đơn đi theo từng món: nhân viên xác nhận lượt gọi, món tự chia về đúng màn Bếp/Bar, bếp bấm xong, nhân viên bưng ra và đánh dấu đã phục vụ.

## Vòng đời trạng thái

**Từng món** (`order_items.status`):
```
Chờ xác nhận --[NV xác nhận]--> Đang làm --[Bếp làm xong]--> Sẵn sàng --[Bưng ra bàn]--> Đã phục vụ
Chờ xác nhận --[khách/NV hủy]--> Đã hủy
Đang làm --[NV hủy, ghi lý do]--> Đã hủy
```

### Hủy món (H-08, S-05)

- **Khách tự hủy (H-08)**: `POST /api/customer/sessions/{token}/items/{id}/cancel` — chỉ khi phiên `open`, cả lượt gọi và món đều `pending`; ghi `cancel_reason = "Khách tự hủy"`, `cancelled_by = NULL`, audit `order_item.cancel`, khóa dòng `FOR UPDATE`. Lỗi 404 `invalid_session_token`/`item_not_found`, 409 `session_closed`/`item_not_cancellable`. FE: nút **Hủy** cho món Chờ xác nhận ở trang "Đơn của bàn" (`OrdersView.vue`, `cancelOrderItem`), bấm là hủy ngay.
- **Nhân viên hủy (S-05)**: `POST /branches/{branch}/order-items/{id}/cancel` (nhóm `SERVICE` + `require_branch`; Kitchen 403), body tùy chọn `{"reason"?: string}` (trim, ≤ 500 ký tự). Món `pending`: Owner/Manager/Staff hủy được, lý do không bắt buộc. Món `cooking`: chỉ Owner/Manager, bắt buộc lý do (thiếu → 422 `errors.reason`, Staff → 403 `forbidden`) — BR-09. Món `ready`/`served`/`cancelled` → 409 `item_not_cancellable`; phiên đóng → 409 `session_closed`; khác chi nhánh/không tồn tại → 404 `not_found`. Ghi `status='cancelled'`, `cancel_reason`, `cancelled_by`, `cancelled_at`, audit `order_item.cancel`. Lý do là văn bản tự do (UI S-06 gợi ý lựa chọn BR-09); hủy theo từng dòng món, không có API hủy cả lượt.
- **UI hủy món (S-06)**: `CancelItemDialog.vue` gợi ý nhanh "Khách đổi ý / Làm sai / Hết nguyên liệu" + ô tự do ≤ 500 (`CANCEL_REASONS`, `CANCEL_REASON_MAX`, `validateCancelReason`, `cancelItem` trong `lib/serviceBatches.ts`). `/admin/orders` (`PendingBatchesView.vue`): nút "Hủy món" cho món Chờ xác nhận (Owner/Manager/Staff), lý do tùy chọn, lượt rỗng sau khi hủy hết món bị ẩn ở FE. `/kds` (`KdsBoardView.vue`): nút "Hủy món" cho món Đang làm, chỉ Owner/Manager thấy, lý do bắt buộc (BR-09), ẩn ở chế độ Gộp món. 409/404 → báo lỗi + tải lại; 403/422 → hiện lỗi trong hộp thoại.

**Phiên bàn** (`table_sessions.status`):
```
Đang mở --[NV đóng bàn khi khách về]--> Đã đóng
```

Món hủy không tính vào tổng nhưng vẫn lưu kèm người hủy và lý do. Sau khi phiên Đã đóng, lần quét QR tiếp theo mở phiên mới. Mọi đơn, KDS và thông báo chỉ trong phạm vi chi nhánh của bàn.

## Chờ bưng → Đã phục vụ (S-10)

- `GET /branches/{branch}/order-items/ready` (nhóm `SERVICE` + `require_branch`; Kitchen 403) — món `ready` của các phiên `open` thuộc chi nhánh, sắp `ready_at, id`, trả `[{id, session_id, table_name, name, qty, note, ready_at}]`; khớp hợp đồng giả định của FE S-11 (`lib/readyItems.ts`).
- `POST /branches/{branch}/order-items/{id}/serve` — transaction + `FOR UPDATE`: 404 món không thuộc chi nhánh; 409 `item_not_ready` nếu không `ready`; 409 `session_closed` nếu phiên không `open`; thành công đặt `status='served'`, `served_at=NOW()`, trả `{id, status: "served", served_at}`. Không audit (giống K-03); phát `OrderItemStatusChanged` cho khách qua RT-06. Code `handlers/service_batches.rs`, test `tests/service_batches.rs`.

## Thêm món hộ khách (S-15)

- `POST /branches/{branch}/sessions/{id}/orders` (nhóm `SERVICE` + `require_branch`; Owner/Manager/Staff đúng chi nhánh, Kitchen 403), body giống H-03 (`{idempotency_key, note?, lines:[{item_id, qty, option_ids?, seen_price?, note?}]}`) → 201 `{id, status, replayed: false}` hoặc 200 `replayed: true` khi trùng khóa; lượt gọi lưu `order_batches.source = 'staff'`. 404 phiên khác chi nhánh; 409 `session_closed`; 422 `invalid_line_count`/`errors.line_i` như khách (BR-01/02/08/17). Dùng chung helper `create_batch`/`finish_create` với H-03 (`handlers/orders.rs::staff_create`). Không chặn `ordering_enabled` (cờ dành cho khách tự gọi), vẫn áp dụng `auto_confirm`.
- FE: màn `SessionOrderView.vue` (route `/admin/sessions/:id/order`, `submitStaffOrder` trong `lib/tableOrders.ts`) dùng lại menu chi nhánh (`fetchBranchMenu`), `CategoryBar`, `MenuItemList`, `ItemDetailSheet`, `useCartStore`, `parseLineIssues`; nút "Thêm món" trên bàn có phiên ở sơ đồ bàn (`TableMapView.vue`). Test `session-order.spec.ts`, `staff_order.rs`.

## Xác nhận đơn
- Mặc định: **nhân viên xác nhận từng lượt gọi** trước khi xuống bếp (chặn khách gọi đùa) — `branches.auto_confirm = false`. Chủ quán có thể bật **Tự động xác nhận**. Khi bật, món vào thẳng `cooking` (khách không tự hủy được nữa).
- Lượt gọi chờ quá 3 phút chưa xác nhận → nhắc bằng âm thanh + tô đỏ trên màn Staff.
- Nhân viên có thể sửa lượt gọi trước khi xác nhận (bớt món, sửa ghi chú) và thêm món hộ khách.

## Màn hình bếp (KDS)
- Mỗi trạm (Bếp, Bar) chỉ thấy món thuộc trạm mình; thẻ theo lượt gọi: số bàn, giờ gọi, thời gian đã chờ, món + tùy chọn + ghi chú (tô nổi).
- Sắp xếp **cũ nhất lên đầu**; thẻ quá 15 phút đổi màu cảnh báo (ngưỡng cấu hình được).
- Bấm từng món hoặc cả thẻ để chuyển Đang làm → Sẵn sàng; có nút Hoàn tác trong 10 giây.
- **Chế độ gộp món**: "Phở bò × 7" tổng hợp từ nhiều bàn để bếp nấu theo mẻ.

### Đổi màu thẻ quá ngưỡng (K-05)
- BE: `GET /branches/{branch}/kitchen/settings` trả `{ kitchen_alert_minutes }` cho nhóm quyền KITCHEN (Owner/Manager/Kitchen đúng chi nhánh) — chỉ trả ngưỡng, không nới quyền cấu hình B-07 (`GET/PUT /branches/{id}/settings` vẫn chỉ Owner/Manager). Test `app/be/tests/kitchen_items.rs`.
- FE: `KITCHEN_ALERT_DEFAULT = 15`, `fetchKitchenAlertMinutes`, `isOverdue` = `waitMinutes >= ngưỡng` trong `lib/kdsCards.ts`; `KdsBoardView.vue` tải ngưỡng không chặn thẻ (lỗi dùng mặc định 15), thẻ quá giờ gắn class `sora-kds-card--alert` (viền/nền đỏ, giờ chờ đổi đỏ); tải lại khi đổi chi nhánh/trạm và theo vòng thăm dò 30 giây. Không áp dụng ở chế độ gộp món (K-06).

### Chuyển trạng thái + Hoàn tác 10 giây (K-04)
- FE gọi API K-03 (`POST .../kitchen/items/{id}/ready`, `.../batches/{id}/ready`, `.../items/undo`) qua `markItemReady`, `markBatchReady`, `undoReady` trong `lib/kdsCards.ts`. Nút "Sẵn sàng" từng món, "Sẵn sàng cả thẻ"; chuyển thành công bỏ món khỏi bảng ngay, hiện thanh Hoàn tác đếm ngược 10 giây cho thao tác gần nhất (giới hạn 10 giây ở FE, BE không giới hạn); bấm Hoàn tác gọi `undoReady` rồi tải lại bảng; hết giờ tự đóng. 409/404 hiện lỗi, đóng Hoàn tác và tải lại bảng. Chế độ Gộp món không có nút chuyển trạng thái.
- Test FE: `kds-board.spec.ts`, `kds-actions.spec.ts`; ghi chú `app/fe/CLAUDE.md`.

## Thông báo thời gian thực

| Sự kiện | Ai nhận | Cách báo |
| --- | --- | --- |
| Lượt gọi mới | Staff chi nhánh | `order.batch.created` trên `branch.{id}.service` → màn "Đơn chờ xác nhận" tải lại (RT-04) |
| Lượt gọi được xác nhận, hủy món | Kitchen liên quan chi nhánh | `OrderBatchConfirmed`/`OrderItemCancelled` trên `branch.{id}.kitchen` → KDS tải lại (RT-05) |
| Món sẵn sàng | Staff | Danh sách "Chờ bưng" (realtime `order.ready.changed`, RT-11) |
| Gọi nhân viên | Staff | Bàn nhấp nháy (G-03: chưa realtime, hiện thăm dò 10 giây — xem [[goi-nhan-vien]]) |
| Đổi trạng thái món, hủy món | Khách tại bàn | `OrderItemStatusChanged` trên `session.{token}` → trang "Đơn của bàn" cập nhật tại chỗ (RT-06) |
| Đóng bàn, chuyển bàn | Khách tại bàn | Cập nhật trang "Đơn của bàn" (RT-07 chưa làm) |
| Món vừa hết/đổi giá | Mọi khách xem menu chi nhánh đó | Món cập nhật ngay trên menu |

Xem [[thoi-gian-thuc]] cho tên kênh cụ thể.

## Đóng bàn
- Nhân viên đóng bàn khi khách rời; phiên lưu toàn bộ món đã gọi, món hủy, tổng tiền món đã **phục vụ**.
- Bàn còn món Chờ xác nhận hoặc Đang làm → cảnh báo, phải xác nhận/hủy trước khi đóng.
- **Mở lại phiên vừa đóng nhầm**: trong 10 phút, chỉ Manager/Owner, ghi nhật ký.

## Liên quan
[[luong-khach-goi-mon]] (gửi đơn tạo order_batch) · [[ban-va-qr]] (sơ đồ bàn, chuyển/gộp/mở bàn) · [[quy-tac-nghiep-vu]] (BR-09, BR-11) · [[mo-hinh-du-lieu]] (`order_batches`, `order_items`) · [[vai-tro-va-quyen]] · [[lo-trinh-trien-khai]] (Làn H, S, K)

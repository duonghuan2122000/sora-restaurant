# Plan S-10 (chế độ gọn)

- Thêm handler `ready_items` + `serve` vào `app/be/src/http/handlers/service_batches.rs` (cùng file S-01/S-05), dùng `OrderItem`/`ItemParam` sẵn có nếu trùng tên thì tái dùng `ItemParam`.
- Route trong `app/be/src/routes/web.rs`, nhóm `SERVICE` + `require_branch` (Owner/Manager/Staff; Kitchen 403):
  - `GET /branches/{branch}/order-items/ready` — món `ready` của phiên `open` thuộc chi nhánh, `ORDER BY i.ready_at, i.id`; trả `{id, session_id, table_name, name, qty, note, ready_at}` (`CAST(... AS CHAR)`).
  - `POST /branches/{branch}/order-items/{id}/serve` — transaction + `FOR UPDATE` trên dòng món join phiên; 404 nếu không thuộc chi nhánh; 409 `item_not_ready` nếu không `ready`; 409 `session_closed` nếu phiên không `open`; cập nhật `status='served', served_at=NOW()`; trả `{id, status, served_at}`.
- Không audit, không migration, không realtime. Bám hợp đồng FE S-11 (`lib/readyItems.ts`).
- Test tích hợp: thêm vào `app/be/tests/service_batches.rs` (tận dụng `fixture`/`login`), thêm helper đặt `status='ready'` và `ready_at`.
- Rủi ro: thứ tự `ready_at` khi NULL (chỉ đặt khi `ready` nên luôn có); cạnh tranh hai người bấm cùng lúc phải khóa dòng.
- Bằng chứng: `.specify/specs/S-10/evidence/test.log` + `testcases.md`; ghi chú wiki: `.specify/specs/S-10/wiki-note.md`.

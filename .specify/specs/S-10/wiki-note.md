# Ghi chú wiki: S-10 — API "Chờ bưng" + đánh dấu Đã phục vụ

- **Đã làm**: 2 API BE trong nhóm `SERVICE` + `require_branch` (Owner/Manager/Staff; Kitchen 403), bám hợp đồng FE S-11 (`app/fe/src/lib/readyItems.ts`):
  - `GET /branches/{branch}/order-items/ready` — món `ready` của các phiên `open` thuộc chi nhánh, `ORDER BY ready_at, id`; trả `[{id, session_id, table_name, name, qty, note, ready_at}]` (`ready_at` dạng chuỗi datetime).
  - `POST /branches/{branch}/order-items/{id}/serve` — transaction + `FOR UPDATE`: 404 nếu món không thuộc chi nhánh; 409 `item_not_ready` nếu không ở trạng thái `ready`; 409 `session_closed` nếu phiên không `open`; thành công đặt `status='served'`, `served_at=NOW()`, trả `{id, status: "served", served_at}`.
- **File code chính**: `app/be/src/http/handlers/service_batches.rs` (`ReadyItem`, `ready_items`, `Served`, `serve`), `app/be/src/routes/web.rs`, `app/be/tests/service_batches.rs` (4 test S-10 mới, tổng 14 test file).
- **Quyết định/quy tắc mới**: không audit chuyển trạng thái món sang Đã phục vụ (giống K-03); không migration (cột đã có từ H-01); Chờ bưng chỉ gồm phiên đang mở; không realtime (RT-05). Không đổi `docs/`.
- **Trang wiki nên cập nhật**: `wiki/nghiep-vu/xu-ly-don-va-kds.md` (luồng Chờ bưng → Đã phục vụ), trang API/route làn S, `wiki/lo-trinh/trang-thai-code.md` (S-10 ✅).

# Hợp đồng API: Nhân viên xử lý yêu cầu (G-03)

Tất cả route nằm dưới `/api`, nhóm `SERVICE` (Owner/Manager/Staff), yêu cầu chi nhánh được giao (`require_branch`).

## GET `/branches/{branch}/service-requests`

Trả mảng yêu cầu đang mở (`pending`, `acknowledged`) của các phiên `open` thuộc chi nhánh, xếp cũ nhất trước.

```json
[
  {
    "id": 12,
    "session_id": 58,
    "table_name": "B01",
    "type": "call_staff",
    "note": null,
    "status": "pending",
    "created_at": "2026-12-19 10:05:00",
    "handled_by": null,
    "handled_by_name": null
  }
]
```

Lỗi: `403 forbidden` (bếp, hoặc chi nhánh không được giao), `401 unauthenticated`.

## POST `/branches/{branch}/service-requests/{id}/acknowledge`

Chuyển `pending` → `acknowledged`, ghi `handled_by`/`handled_at`.

- `200`: `{ "id": 12, "status": "acknowledged", "handled_by": 7, "handled_at": "2026-12-19 10:06:00" }`
- `404 not_found`: không có yêu cầu thuộc chi nhánh.
- `409 session_closed`: phiên bàn đã đóng.
- `409 request_not_pending`: yêu cầu không còn ở trạng thái `pending`.

## POST `/branches/{branch}/service-requests/{id}/resolve`

Chuyển `pending` hoặc `acknowledged` → `resolved`, ghi `handled_by`/`handled_at`.

- `200`: `{ "id": 12, "status": "resolved", "handled_by": 7, "handled_at": "2026-12-19 10:07:00" }`
- `404 not_found`: không có yêu cầu thuộc chi nhánh.
- `409 session_closed`: phiên bàn đã đóng.
- `409 request_resolved`: yêu cầu đã `resolved` hoặc `cancelled`.

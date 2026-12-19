# wiki-note G-03 — Nhân viên xử lý yêu cầu

- **Đã làm**: API staff xem yêu cầu đang mở của chi nhánh, tiếp nhận (`pending` → `acknowledged`) và xử lý xong
  (`pending`/`acknowledged` → `resolved`), ghi `handled_by` + `handled_at`; màn `/admin/service-requests`
  (nút Tiếp nhận / Xử lý xong, tự làm mới 10 giây); bàn trạng thái `call` nhấp nháy trên sơ đồ bàn.
- **Code BE**: `app/be/src/http/handlers/service_requests.rs` (`index`, `acknowledge`, `resolve`, helper `transition`),
  `app/be/src/routes/web.rs` (nhóm `SERVICE` + `require_branch`), `app/be/tests/service_request_staff.rs` (5 test).
- **Code FE**: `app/fe/src/lib/serviceRequests.ts` (phần staff), `app/fe/src/views/admin/ServiceRequestsView.vue`,
  `app/fe/src/router/admin.ts`, `app/fe/src/lib/admin-nav.ts`, `app/fe/src/views/admin/TableMapView.vue`
  (keyframes `sora-map-blink` + polling 10 giây), `app/fe/src/__tests__/service-requests.spec.ts` (7 test),
  `app/fe/src/__tests__/table-map.spec.ts` (kiểm lớp nhấp nháy).
- **Hợp đồng**: `GET /branches/{b}/service-requests` (phiên `open`, `pending`/`acknowledged`, cũ nhất trước);
  `POST /branches/{b}/service-requests/{id}/acknowledge` → 409 `request_not_pending`;
  `POST .../{id}/resolve` → 409 `request_resolved`; 409 `session_closed`; 404 yêu cầu ngoài chi nhánh; 403 bếp/khác chi nhánh.
- **Quy tắc**: bàn `calling` (và nhấp nháy) khi còn yêu cầu `pending`; đã tiếp nhận thì bàn thôi nhấp nháy nhưng vẫn
  trong danh sách đang mở; giao thức chưa realtime (polling 10 giây, thay ở RT-11); không thêm migration.
- **Wiki nên cập nhật**: nghiệp vụ gọi nhân viên (luồng xử lý, trạng thái), trang API làn G, trang FE quản trị
  (màn yêu cầu + sơ đồ bàn), `lo-trinh/trang-thai-code.md` (G-03).

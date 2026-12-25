---
title: Gọi nhân viên
date: 2026-12-19
tags: [nghiep-vu, goi-nhan-vien, g-01, g-02, g-03]
sources: [docs/nghiep-vu.md#3-luồng-nghiệp-vụ-của-khách, .specify/specs/G-01/spec.md, .specify/specs/G-01/wiki-note.md, .specify/specs/G-02/wiki-note.md, .specify/specs/G-03/wiki-note.md, app/be/src/http/handlers/service_requests.rs, app/fe/src/views/admin/ServiceRequestsView.vue]
---

# Gọi nhân viên

Khách tại bàn gửi yêu cầu nhanh tới nhân viên chi nhánh mà không cần gõ tin nhắn tự do cho mọi trường hợp. Xem bước 7 của [[luong-khach-goi-mon]].

## API (G-01)

`POST /api/customer/sessions/{token}/service-requests` — `token` là token phiên bàn đang mở (xem [[quet-qr-mo-phien]], [[ban-va-qr]]).

| Trường | Ghi chú |
|---|---|
| `type` | `call_staff` \| `need_item` \| `other` |
| `note` | tùy chọn, dùng cho `other` |

- Bảng mới `service_requests` (session_id, type, note, status, handled_by, handled_at) — API xử lý của nhân viên ở mục G-03 dưới đây; nút FE "Gọi nhân viên" là G-02 (`CallStaffSheet.vue`, `/m`).
- **Chặn trùng loại đang mở**: mỗi `type` chỉ 1 yêu cầu `pending`/`acknowledged` cho cùng bàn — tính theo `session_id` của phiên `open` hiện tại (một bàn chỉ có tối đa 1 phiên mở — F-01), không thêm cột `table_id` riêng.
- **Chống spam 30 giây/loại** + **rate limit chung 10 lượt/5 phút theo phiên** (tính cả lượt bị chặn, dùng `rate_limit::attempt`) — mức cụ thể do agent tự chọn vì lộ trình không nêu số.
- Mã lỗi riêng: `invalid_session_token` (404), `session_closed` (409), `duplicate_request` (409), `request_cooldown` (429), `request too_many_requests` (429, rate limit chung).

## Nhân viên xử lý yêu cầu (G-03)

- **Luồng trạng thái**: `pending` (khách vừa gọi) → `acknowledged` (nhân viên tiếp nhận) → `resolved` (xử lý xong); cho phép `pending` → `resolved` trực tiếp. Ghi `handled_by` + `handled_at`, khóa dòng chống race.
- **API** (`app/be/src/http/handlers/service_requests.rs`, nhóm `SERVICE` + `require_branch`; bếp/khác chi nhánh 403):
  - `GET /branches/{branch}/service-requests` — yêu cầu của các phiên `open`, trạng thái `pending`/`acknowledged`, cũ nhất trước. **RT-10** (FE): quá 3 phút ở `pending` thì tô đỏ và nhắc lại âm thanh (ngưỡng cố định, không theo cấu hình chi nhánh, khác K-05 dùng `kitchen_alert_minutes`).
  - `POST /branches/{branch}/service-requests/{id}/acknowledge` — `pending` → `acknowledged`; không còn `pending` → 409 `request_not_pending`.
  - `POST /branches/{branch}/service-requests/{id}/resolve` — `pending`/`acknowledged` → `resolved`; đã xong → 409 `request_resolved`.
  - Lỗi chung: 409 `session_closed` khi phiên đóng, 404 khi yêu cầu ngoài chi nhánh.
- **Quy tắc hiển thị**: bàn ở trạng thái `calling` (và nhấp nháy trên sơ đồ bàn) khi còn yêu cầu `pending`; đã tiếp nhận thì bàn thôi nhấp nháy nhưng vẫn nằm trong danh sách đang mở. Realtime từ RT-11 (`service.request.created`, có âm thanh ở màn Yêu cầu); vẫn giữ thăm dò 10 giây vì thao tác từ thiết bị khác chưa có sự kiện.
- **FE**: màn `/admin/service-requests` (`views/admin/ServiceRequestsView.vue`, `lib/serviceRequests.ts` phần staff, mục điều hướng `admin-nav.ts`) có nút Tiếp nhận / Xử lý xong; `TableMapView.vue` thêm keyframes `sora-map-blink` cho bàn `calling`. Test: `app/be/tests/service_request_staff.rs` (5 ca), `service-requests.spec.ts` (7 ca), `table-map.spec.ts`.
- Không thêm migration (dùng cột `service_requests` đã có từ G-01).

## Liên quan
[[luong-khach-goi-mon]] (bước 7) · [[ban-va-qr]] (sơ đồ bàn, "Gọi nhân viên" là 1 trạng thái màu) · [[quet-qr-mo-phien]] (phiên bàn) · [[thoi-gian-thuc]] (kênh `branch.{id}.service` báo lượt gọi và yêu cầu mới — RT-04, RT-11; RT-10 nhắc lại quá hạn) · [[lo-trinh-trien-khai]] (Làn G)

---
title: Gọi nhân viên
date: 2026-12-06
tags: [nghiep-vu, goi-nhan-vien, g-01]
sources: [docs/nghiep-vu.md#3-luồng-nghiệp-vụ-của-khách, .specify/specs/G-01/spec.md, .specify/specs/G-01/wiki-note.md, app/be/src/http/handlers/service_requests.rs]
---

# Gọi nhân viên

Khách tại bàn gửi yêu cầu nhanh tới nhân viên chi nhánh mà không cần gõ tin nhắn tự do cho mọi trường hợp. Xem bước 7 của [[luong-khach-goi-mon]].

## API (G-01)

`POST /api/customer/sessions/{token}/service-requests` — `token` là token phiên bàn đang mở (xem [[quet-qr-mo-phien]], [[ban-va-qr]]).

| Trường | Ghi chú |
|---|---|
| `type` | `call_staff` \| `need_item` \| `other` |
| `note` | tùy chọn, dùng cho `other` |

- Bảng mới `service_requests` (session_id, type, note, status, handled_by, handled_at) — chưa có API xử lý của nhân viên (G-03) hay nút FE (G-02).
- **Chặn trùng loại đang mở**: mỗi `type` chỉ 1 yêu cầu `pending`/`acknowledged` cho cùng bàn — tính theo `session_id` của phiên `open` hiện tại (một bàn chỉ có tối đa 1 phiên mở — F-01), không thêm cột `table_id` riêng.
- **Chống spam 30 giây/loại** + **rate limit chung 10 lượt/5 phút theo phiên** (tính cả lượt bị chặn, dùng `rate_limit::attempt`) — mức cụ thể do agent tự chọn vì lộ trình không nêu số.
- Mã lỗi riêng: `invalid_session_token` (404), `session_closed` (409), `duplicate_request` (409), `request_cooldown` (429), `request too_many_requests` (429, rate limit chung).

## Liên quan
[[luong-khach-goi-mon]] (bước 7) · [[ban-va-qr]] (sơ đồ bàn, "Gọi nhân viên" là 1 trạng thái màu) · [[quet-qr-mo-phien]] (phiên bàn) · [[thoi-gian-thuc]] (kênh `branch.{id}.service` sẽ báo yêu cầu mới — RT-04/RT-11, chưa làm) · [[lo-trinh-trien-khai]] (Làn G)

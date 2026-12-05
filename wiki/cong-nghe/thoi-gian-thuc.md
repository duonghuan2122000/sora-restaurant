---
title: Thời gian thực (Broadcasting + Reverb)
date: 2026-12-05
tags: [cong-nghe, realtime, reverb, broadcasting]
sources: [docs/yeu-cau-phi-chuc-nang.md#14-thời-gian-thực-bằng-broadcasting--reverb, app/be/src/routes/channels.rs]
---

# Thời gian thực (Broadcasting + Reverb)

Backend phát sự kiện qua queue tới Reverb; Reverb giữ kết nối WebSocket với trình duyệt. Cần chạy cả **queue worker** và **Reverb** (`laravel reverb:start`). Sự kiện cần đẩy ngay (đơn mới, gọi nhân viên) dùng tùy chọn `immediately` để không chờ queue.

> Ủy quyền kênh private: `POST /broadcasting/auth` nằm trong nhóm `web` (session + CSRF), dùng cookie session đã chốt ở N-01; Echo cần `withCredentials: true` và header `X-XSRF-TOKEN` (kiểm chứng ở N-05).

## Kênh dự kiến

| Kênh | Loại | Ai nghe | Sự kiện |
| --- | --- | --- | --- |
| `branch.{id}.service` | private | Staff, Manager của chi nhánh | Lượt gọi mới, gọi nhân viên, món sẵn sàng |
| `branch.{id}.kitchen` | private | Kitchen của chi nhánh | Lượt gọi đã xác nhận, hủy món |
| `branch.{id}.menu` | public | Khách đang xem menu chi nhánh | Món hết, đổi giá |
| `session.{token}` | public, tên kênh chứa token phiên | Khách tại bàn | Trạng thái món, đóng bàn |
| `user.{id}` | private | Từng người dùng | Thông báo cá nhân (duyệt món, giá chung thay đổi) |

- Kênh private được ủy quyền trong `src/routes/channels.rs` theo vai trò và chi nhánh được giao; kênh không đăng ký thì không ai nghe được.
- Frontend: `laravel-echo` + `pusher-js` với `broadcaster: 'reverb'`; theo dõi trạng thái kết nối để tự nối lại và đồng bộ (BR-12, xem [[quy-tac-nghiep-vu]]).
- Biến môi trường: `BROADCAST_CONNECTION=reverb`, `REVERB_APP_ID`, `REVERB_APP_KEY`, `REVERB_APP_SECRET` (chỉ server), `REVERB_HOST`, `REVERB_PORT`, `REVERB_SCHEME`; frontend chỉ nhận app key, host, port, scheme.
- `REVERB_APP_SECRET` **phải có giá trị** — nếu trống app không khởi động, kể cả lúc `key:generate`.

## Trạng thái code hiện tại
`app/be/src/routes/channels.rs` mới chỉ có hàm `routes(_channel: &mut Channels) {}` rỗng — chưa ủy quyền kênh nào. Việc này thuộc N-05 (spike `POST /broadcasting/auth`) và RT-01/RT-02 (ủy quyền `branch.{id}.service`, `branch.{id}.kitchen`, `user.{id}`) trong [[lo-trinh-trien-khai]].

## Mục tiêu hiệu năng
Trễ dưới 2 giây từ lúc khách gửi đơn tới lúc nhân viên thấy; tương tự cho trạng thái món và thông báo.

## Liên quan
[[xu-ly-don-va-kds]] (bảng "Thông báo thời gian thực") · [[kien-truc-cong-nghe]] (điểm cần chốt: queue driver, host Reverb) · [[trang-thai-code]]

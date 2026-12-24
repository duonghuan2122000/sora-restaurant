---
title: Thời gian thực (Broadcasting + Reverb)
date: 2026-12-19
tags: [cong-nghe, realtime, reverb, broadcasting, rt-01, rt-04, rt-05, rt-06]
sources: [docs/yeu-cau-phi-chuc-nang.md#14-thời-gian-thực-bằng-broadcasting--reverb, app/be/src/routes/channels.rs, app/be/src/events.rs, .specify/specs/N-03/, .specify/specs/N-04/, .specify/specs/N-05/, .specify/specs/RT-01/wiki-note.md, .specify/specs/RT-04/wiki-note.md, .specify/specs/RT-05/wiki-note.md, .specify/specs/RT-06/wiki-note.md]
---

# Thời gian thực (Broadcasting + Reverb)

Backend phát sự kiện qua queue tới Reverb; Reverb giữ kết nối WebSocket với trình duyệt. Cần chạy cả **queue worker** và **Reverb** (`laravel reverb:start`). Sự kiện cần đẩy ngay (đơn mới, gọi nhân viên) dùng tùy chọn `immediately` để không chờ queue.

> Ủy quyền kênh private: `POST /broadcasting/auth` nằm trong nhóm `web` (session + CSRF), dùng cookie session đã chốt ở N-01; Echo cần `withCredentials: true` và header `X-XSRF-TOKEN` (kiểm chứng ở N-05).

## Kênh dự kiến

| Kênh | Loại | Ai nghe | Sự kiện |
| --- | --- | --- | --- |
| `branch.{id}.service` | private | Staff, Manager của chi nhánh | Lượt gọi mới (`order.batch.created`, RT-04); gọi nhân viên (`service.request.created`), món sẵn sàng và hoàn tác (`order.ready.changed`) — RT-11 |
| `branch.{id}.kitchen` | private | Kitchen của chi nhánh | Lượt gọi đã xác nhận (`OrderBatchConfirmed`), hủy món (`OrderItemCancelled`) — RT-05 |
| `branch.{id}.menu` | public | Khách đang xem menu chi nhánh | Món hết, đổi giá (RT-08) |
| `session.{token}` | public, tên kênh chứa token phiên | Khách tại bàn | Trạng thái món (`OrderItemStatusChanged`, RT-06); đóng/chuyển bàn (RT-07) |
| `user.{id}` | private | Từng người dùng | Thông báo cá nhân: `OwnItemPending`/`OwnItemDecided` (P-08, món riêng gửi/duyệt/từ chối) |

- Kênh private được ủy quyền trong `src/routes/channels.rs` theo vai trò và chi nhánh được giao; kênh không đăng ký thì không ai nghe được.
- Frontend: `laravel-echo` + `pusher-js` với `broadcaster: 'reverb'`; theo dõi trạng thái kết nối để tự nối lại và đồng bộ (BR-12, xem [[quy-tac-nghiep-vu]]).
- Biến môi trường: `BROADCAST_CONNECTION=reverb`, `REVERB_APP_ID`, `REVERB_APP_KEY`, `REVERB_APP_SECRET` (chỉ server), `REVERB_HOST`, `REVERB_PORT`, `REVERB_SCHEME`; frontend chỉ nhận app key, host, port, scheme.
- `REVERB_APP_SECRET` **phải có giá trị** — nếu trống app không khởi động, kể cả lúc `key:generate`.

## Kết quả spike N-03 (đã chốt)

- **Driver queue: `database`** (bảng `jobs` trong MySQL, migration `2026_12_05_000002_create_jobs_table`). Không thêm Redis; Redis chỉ cân nhắc nếu lưu lượng vượt bảng `jobs`.
- **Dev chạy đúng thứ tự**: `queue:work --sleep=1` → `reverb:start` → API. `--sleep=1` là bắt buộc: mặc định worker chờ 3 giây giữa các lần kiểm tra, làm sự kiện qua queue trễ ~3 s.
- **Độ trễ đo được** (Reverb local, cùng máy): qua queue ~0,29 s (worker `--sleep=1`); `immediately` ~3 ms, không cần worker. Cả hai đạt SC-001 (dưới 2 s).
- **Độ bền**: worker tắt → job nằm trong `jobs`, gửi lại sau khi bật worker. `immediately` vẫn tới client khi worker tắt.
- **Tự host Reverb**: chạy như tiến trình riêng bằng `reverb:start`; production đặt sau reverse proxy TLS (`REVERB_SERVER_PATH` nếu có tiền tố), hoặc dùng Reverb trên Laravel Cloud. Chưa kiểm chứng: reverse proxy/TLS và giám sát tiến trình.
- **Sự kiện và route thử (tạm)**: `BroadcastSpikeQueued`/`BroadcastSpikeImmediate` trên kênh public `spike.reverb`; route `POST /api/realtime/spike/queued` và `/immediate`, chưa có xác thực. **Phải gỡ trước khi lên production.**
- Bằng chứng: `.specify/specs/N-03/evidence/` (log, `ws-client.mjs`, `testcase.md`).

## Kết quả spike N-04 (đã chốt) — Echo trên Vue

- **Thư viện client đã chốt**: `laravel-echo` + `pusher-js` trực tiếp (không dùng `@laravel/echo-react` vì đó là ví dụ cho React trong tài liệu gốc), qua hàm `createEcho()` (`app/fe/src/lib/echo.ts`), cấu hình bằng `VITE_REVERB_APP_KEY`, `VITE_REVERB_HOST`, `VITE_REVERB_PORT`, `VITE_REVERB_SCHEME`, `VITE_API_URL`.
- **Phát hiện quan trọng — tiền tố namespace khi `.listen()`**: backend laravel-rust phát tên event trần (`BroadcastSpikeQueued`, không có `App\Events\`), nhưng Echo mặc định tự thêm tiền tố namespace kiểu Laravel PHP khi tên event không bắt đầu bằng dấu `.`. Phải gọi `echo.channel(...).listen('.BroadcastSpikeQueued', ...)` (**có dấu `.` ở đầu**) thì mới nhận được sự kiện; thiếu dấu `.` thì không nhận được gì mà không báo lỗi. Quy tắc này áp dụng cho mọi event sau này (RT-01/RT-02…), không riêng spike.
- **Độ trễ đo được**: sự kiện tới client Echo trong dưới 2 giây (đạt SC-001 của N-04), khớp số liệu N-03.
- **Quản lý trạng thái kết nối**: bind `connection.bind('connected' | 'unavailable' | 'failed' | 'error', ...)` để phân biệt đang kết nối / đã kết nối / lỗi — không chỉ dựa vào việc có nhận được event hay không.
- **Dọn kết nối khi rời trang**: gọi `echo.leaveChannel(<kênh>)` rồi `echo.disconnect()` trong `onUnmounted`, tránh để lại kết nối WebSocket treo.
- **Trang kiểm chứng (tạm, sẽ gỡ)**: `app/fe/src/views/EchoSpikeView.vue`, route `/spike/echo` (`app/fe/src/router/index.ts`), dùng lại kênh thử `spike.reverb` và hai event của N-03.
- Bằng chứng: `.specify/specs/N-04/evidence/` (log Node dùng chính `laravel-echo`/`pusher-js`, không phải browser thật do môi trường agent không có GUI — xem `testcase.md`).

## Kết quả spike N-05 (đã chốt) — ủy quyền kênh private
- **Server**: callback kênh trong `channels.rs` nhận `Authenticated<User>`: khách → 403 tự động; kênh chưa đăng ký → 403; callback `false` → 403; đã đăng nhập + `true` → 200 kèm chữ ký. Thiếu `X-XSRF-TOKEN` → 419. Kênh thử: `private-spike.private` (cho phép), `private-spike.denied` (luôn từ chối); route phát `POST /api/realtime/spike/private` (tạm).
- **Client**: pusher-js mặc định dùng XHR không gửi cookie chéo cổng và không có CSRF → `createEcho()` truyền `channelAuthorization.customHandler` (`channelAuthorizer` trong `echo.ts`) dùng `fetch` với `credentials: 'include'` và `X-XSRF-TOKEN` đọc lúc gọi.
- **Đo thật** (Reverb + API + Echo/pusher-js trong Node): đăng nhập nhận sự kiện sau ~23 ms; khách bị 403, không nhận gì.
- **Bẫy test**: kết nối broadcast `discard` mặc định của test luôn 403 ở `/broadcasting/auth`; dùng `#[laravel::test(app = ...)]` đặt `BROADCAST_CONNECTION=reverb` + khóa giả. `cargo test` không kiểm được CSRF 419 (client test luôn same-origin).
- Bằng chứng: `.specify/specs/N-05/evidence/`. Chưa kiểm trong trình duyệt thật. Quy tắc theo chi nhánh/vai trò: RT-01.

## Kết quả RT-01 (đã chốt) — ủy quyền kênh `branch.{id}.service`, `branch.{id}.kitchen`

- Hàm `branch_service`/`branch_kitchen` + `authorize_branch_channel` trong `src/routes/channels.rs`: `branch.{id}.service` cho Owner/Manager/Staff được giao chi nhánh; `branch.{id}.kitchen` cho Owner/Manager/Kitchen được giao chi nhánh. Owner/Manager nghe được cả hai kênh của chi nhánh mình quản lý, dù không trực tiếp phục vụ/làm bếp.
- Tái dùng `roles::SERVICE`/`roles::KITCHEN` (A-04) và `branches::branch_access` (A-05) — không định nghĩa lại quy tắc "được giao chi nhánh" ở nơi khác.
- Chỉ lỗi 403/404 từ `branch_access` được map thành "từ chối" kênh; lỗi kỹ thuật khác lan ra ngoài (tránh false-negative khi DB lỗi tạm thời dưới tải cao — gặp lúc test `cargo test` chạy nhiều binary song song).
- Giữ nguyên kênh thử `spike.private`/`spike.denied` của N-05 (chưa gỡ, vì `tests/broadcast_auth.rs` còn dùng) — sẽ gỡ khi RT-04/RT-05 thay bằng sự kiện thật.
- Test: `app/be/tests/channels_realtime.rs`, 9 kịch bản (đúng/sai vai trò, đúng/sai chi nhánh, chưa đăng nhập, chi nhánh không tồn tại).
- Còn lại: gắn sự kiện thật vào 2 kênh này (RT-04/RT-05).

## Trạng thái code hiện tại
`app/be/src/routes/channels.rs` có các kênh nghiệp vụ thật: `branch.{id}.service`, `branch.{id}.kitchen` (RT-01), `user.{id}` (RT-02); kênh công khai `session.{token}` dùng từ RT-06. Kênh thử `spike.private`/`spike.denied`/`spike.reverb` (N-03/N-05) vẫn giữ vì test cũ còn dùng. Sự kiện nghiệp vụ đã gắn: `order.batch.created` trên `branch.{id}.service` (RT-04), `OrderBatchConfirmed`/`OrderItemCancelled` trên `branch.{id}.kitchen` (RT-05), `OrderItemStatusChanged` trên `session.{token}` (RT-06). Phía frontend đã dùng `useEcho` + `ConnectionBanner` + `useResyncOnReconnect` ở màn đơn chờ xác nhận (RT-04), KDS (RT-05), trang "Đơn của bàn" (RT-06). Kênh `user.{id}` (RT-02) nay có sự kiện thật từ P-08. Còn lại: đóng/chuyển bàn (RT-07), menu (RT-08).

## Kết quả RT-04, RT-05, RT-06 (đã chốt)

- **RT-04** — `OrderBatchCreated` (`order.batch.created`, private `branch.{id}.service`, `immediately`, payload `batch_id, session_id, table_name, source`) phát trong `handlers/orders.rs::finish_create` khi tạo mới lượt `pending` (khách H-03 hoặc nhân viên thêm hộ S-15); không phát khi replay idempotency hoặc `auto_confirm`. FE `PendingBatchesView.vue` nghe kênh chi nhánh đang làm việc rồi `load(true)` (event chỉ là tín hiệu tải lại API). Test `tests/order_broadcast.rs` 4 ca, `pending-batches-realtime.spec.ts` 5 ca.
- **RT-05** — `OrderBatchConfirmed` / `OrderItemCancelled` (private `branch.{id}.kitchen`, `immediately`) phát khi xác nhận lượt gọi, tạo đơn `auto_confirm`, hủy món (S-05 và H-08); không phát khi thao tác lỗi/replay. FE `subscribeKitchen(echo, branchId, onChange)` trong `lib/kdsCards.ts`, `KdsBoardView.vue` tải lại khi có event, vẫn giữ thăm dò 30 giây làm lưới an toàn. Test `tests/kitchen_events.rs` 7 ca, `kds-realtime.spec.ts`.
- **RT-06** — `OrderItemStatusChanged` (public `session.{token}`, `immediately`, payload `item_id, batch_id, status, cancel_reason`; token không nằm trong payload) phát sau commit ở mọi chỗ đổi `order_items.status` (xác nhận, bếp xong/hoàn tác, phục vụ, hủy nhân viên/khách). FE `OrdersView.vue` nghe `.OrderItemStatusChanged`, cập nhật tại chỗ bằng `applyItemStatus` (idempotent), rời kênh khi unmount, thêm `ConnectionBanner` + `useResyncOnReconnect`. Test `tests/session_realtime.rs` 6 ca, `orders-view.spec.ts`. Hủy hàng loạt khi đóng bàn thuộc RT-07; sửa số lượng/xóa món trước xác nhận (S-03) chưa phát sự kiện.
- Quy ước: event cần đẩy ngay dùng `immediately`; lỗi phát sóng chỉ `laravel::report`, không làm hỏng thao tác đã lưu; tên event có dấu chấm thì FE nghe với dấu `.` đầu.

## Composable `useEcho` (RT-03)
- `app/fe/src/composables/useEcho.ts`: một instance Echo dùng chung (đếm tham chiếu, đóng khi component cuối rời); `state` = `connecting|connected|offline` theo `state_change` của pusher-js, tự nối lại do pusher-js. `ConnectionBanner.vue` hiện "Mất kết nối" (BR-12), chưa gắn vào layout nào. Đồng bộ lại dữ liệu sau nối lại do từng màn RT-04…RT-08 / RT-12 làm.

## Mục tiêu hiệu năng
Trễ dưới 2 giây từ lúc khách gửi đơn tới lúc nhân viên thấy; tương tự cho trạng thái món và thông báo.

## Liên quan
[[xu-ly-don-va-kds]] (bảng "Thông báo thời gian thực") · [[kien-truc-cong-nghe]] (điểm cần chốt: queue driver, host Reverb) · [[trang-thai-code]]

## Đóng bàn, chuyển bàn (2026-12-19)

- **RT-07** (PR #235, BE+FE): `TableSessionClosed` (đóng bàn, tự đóng BR-11) và `TableSessionMoved` phát sau commit trên `session.{token}`; `SessionChannel.vue` ở `CustomerLayout` cho mọi trang khách. Trang con dùng chung kênh chỉ `stopListening`, không `leaveChannel`. `GET /customer/sessions/{token}/orders` thêm `session.table_id|table_name|merged_table_ids`. Chưa có sự kiện gộp bàn/mở lại phiên; khách ở bàn đã gộp không đổi theo bàn chính.

Liên quan: [[luong-khach-goi-mon]].

## Menu (RT-08)

- **RT-08** (PR #239 + #242, BE+FE): `MenuChanged` trên `branch.{id}.menu`; menu chi nhánh, menu tại bàn, giỏ, xác nhận cập nhật ngay (BR-01). Menu trả `option_groups`; server chặn tùy chọn hết tại chi nhánh. Đầu trang menu (giờ mở cửa, thông báo) còn dữ liệu giả.

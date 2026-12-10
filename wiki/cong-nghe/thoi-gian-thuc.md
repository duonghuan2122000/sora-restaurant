---
title: Thời gian thực (Broadcasting + Reverb)
date: 2026-12-06
tags: [cong-nghe, realtime, reverb, broadcasting, rt-01]
sources: [docs/yeu-cau-phi-chuc-nang.md#14-thời-gian-thực-bằng-broadcasting--reverb, app/be/src/routes/channels.rs, .specify/specs/N-03/, .specify/specs/N-04/, .specify/specs/N-05/, .specify/specs/RT-01/wiki-note.md]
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
`app/be/src/routes/channels.rs` có 2 kênh nghiệp vụ thật (RT-01: `branch.{id}.service`, `branch.{id}.kitchen`) cạnh 2 kênh thử N-05 (`spike.private`, `spike.denied`, chưa gỡ). Đường phát sự kiện đã thông (N-03) qua `src/events.rs` và `src/routes/api/realtime.rs`, nhưng vẫn chỉ dùng kênh thử `spike.reverb` cho sự kiện — chưa có sự kiện nghiệp vụ nào gắn vào `branch.{id}.service`/`.kitchen` (chờ RT-04/RT-05). Phía frontend, client Echo đã dựng xong và kiểm chứng được (N-04) qua `EchoSpikeView.vue`, nhưng chỉ với kênh public thử. `user.{id}` đã ủy quyền thật (RT-02, chỉ đúng chủ tài khoản). Việc còn lại: composable Echo dùng chung (RT-03).

## Composable `useEcho` (RT-03)
- `app/fe/src/composables/useEcho.ts`: một instance Echo dùng chung (đếm tham chiếu, đóng khi component cuối rời); `state` = `connecting|connected|offline` theo `state_change` của pusher-js, tự nối lại do pusher-js. `ConnectionBanner.vue` hiện "Mất kết nối" (BR-12), chưa gắn vào layout nào. Đồng bộ lại dữ liệu sau nối lại do từng màn RT-04…RT-08 / RT-12 làm.

## Mục tiêu hiệu năng
Trễ dưới 2 giây từ lúc khách gửi đơn tới lúc nhân viên thấy; tương tự cho trạng thái món và thông báo.

## Liên quan
[[xu-ly-don-va-kds]] (bảng "Thông báo thời gian thực") · [[kien-truc-cong-nghe]] (điểm cần chốt: queue driver, host Reverb) · [[trang-thai-code]]

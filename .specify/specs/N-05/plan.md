# Kế hoạch triển khai: Spike ủy quyền kênh riêng tư

**Mã PBI**: N-05
**Liên kết spec**: .specify/specs/N-05/spec.md
**Ngày tạo**: 2026-12-05

## Ngữ cảnh kỹ thuật

- Backend: Rust 1.99, Laravel for Rust 0.1.6, feature `reverb`; kênh đăng ký ở `app/be/src/routes/channels.rs` (`channel.private(pattern, callback)`), phục vụ `POST /broadcasting/auth` trong nhóm `web` (session + CSRF).
- Frontend: Vue 3 + Laravel Echo + pusher-js, `createEcho()` ở `app/fe/src/lib/echo.ts`.
- Xác thực: cookie session + CSRF (đã chốt N-01); Echo cần `withCredentials` và header `X-XSRF-TOKEN`.
- Lưu trữ: không migration mới. Kiểm thử: `cargo test` (MySQL) và vitest.
- Ràng buộc: spike ≤ 2 giờ; route/kênh thử tạm.

## Kiểm tra theo hiến pháp dự án

Không có `.specify/memory/constitution.md`; đối chiếu `CLAUDE.md`: không thanh toán/tenant — không liên quan; ghi tiếng Việt — tuân thủ. ✅

## Giai đoạn 0 — Kết quả nghiên cứu

Xem `research.md`.

## Giai đoạn 1 — Thiết kế

- Không có data model mới.
- Hợp đồng: `POST /broadcasting/auth` (form `socket_id`, `channel_name`), 200 + `auth` khi được phép, 403 khi từ chối.
- Kịch bản chạy tay: `quickstart.md`.

## Cấu trúc dự án dự kiến

- `app/be/src/routes/channels.rs`: thêm `spike.private` (cần `Authenticated<User>`) và `spike.denied` (luôn false).
- `app/be/src/events.rs`: thêm `BroadcastSpikePrivate` phát lên `private = "spike.private"`.
- `app/be/src/routes/api/realtime.rs`: route thử `POST /realtime/spike/private`.
- `app/be/tests/broadcast_auth.rs`: test ủy quyền (đăng nhập được, khách bị từ chối, kênh denied bị từ chối, thiếu CSRF).
- `app/fe/src/lib/echo.ts`: thêm `withCredentials` + header `X-XSRF-TOKEN` cho auth.
- `app/fe/src/views/PrivateEchoSpikeView.vue` + route `/spike/echo-private`; test vitest.
- `docs/yeu-cau-phi-chuc-nang.md`: ghi kết quả.

## Rủi ro & ngoại lệ có lý do

- Cookie `XSRF-TOKEN` đọc từ JS lúc xin quyền; Echo cần callback `authorizer`/`headers` động vì token có thể xoay — dùng `authorizer` tự gọi `fetch` với `credentials: 'include'`.
- Route/kênh thử phải gỡ trước production.

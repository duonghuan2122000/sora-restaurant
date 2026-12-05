# Danh sách Task: Spike ủy quyền kênh riêng tư

**Mã PBI**: N-05
**Nguồn**: plan.md, spec.md, research.md, quickstart.md

## Pha 1: Setup

- [X] T001 Cài toolchain Rust 1.99 đầy đủ và `cargo fetch`, kiểm tra build tại `app/be`; cài `npm install` tại `app/fe`

## Pha 2: Foundational

- [X] T002 Thêm sự kiện `BroadcastSpikePrivate` (kênh `private = "spike.private"`) tại `app/be/src/events.rs`
- [X] T003 Thêm route thử `POST /realtime/spike/private` tại `app/be/src/routes/api/realtime.rs`

## Pha 3: User Story 1 - Người đã đăng nhập nghe được kênh riêng tư (P1)

**Mục tiêu**: đăng nhập thì được phép, chưa đăng nhập thì bị từ chối.
**Tiêu chí kiểm thử độc lập**: test BE cho `/broadcasting/auth` + test FE.

- [X] T004 [US1] Đăng ký kênh `spike.private` (`Authenticated<User>`) và `spike.denied` (luôn false) tại `app/be/src/routes/channels.rs`
- [X] T005 [P] [US1] Viết test ủy quyền (đăng nhập được; khách bị từ chối; đăng xuất bị từ chối; kênh denied bị từ chối; sự kiện phát lên `private-spike.private`) tại `app/be/tests/broadcast_auth.rs`
- [X] T006 [P] [US1] Thêm `authorizer` tùy biến (fetch `credentials: 'include'` + `X-XSRF-TOKEN`) vào `createEcho()` tại `app/fe/src/lib/echo.ts`
- [X] T007 [US1] Tạo trang `app/fe/src/views/PrivateEchoSpikeView.vue` và route `/spike/echo-private` tại `app/fe/src/router/index.ts`
- [X] T008 [P] [US1] Viết test vitest cho authorizer tại `app/fe/src/__tests__/echo.spec.ts`

## Pha cuối: Polish & Cross-cutting

- [X] T009 Chạy `cargo fmt --check`, `cargo clippy --all-targets`, `cargo test`, `npm run test`/type-check/lint tại `app/fe`; lưu log vào `.specify/specs/N-05/evidence/`
- [X] T010 Viết `.specify/specs/N-05/evidence/testcase.md` (kết quả thật) và ghi kết luận + cấu hình vào `docs/yeu-cau-phi-chuc-nang.md` mục 1.5/7

## Sơ đồ phụ thuộc

T001 → T002/T003 → T004 → T005; T006 → T007 → T008; T009 → T010.

## Chiến lược triển khai

Chỉ một user story (MVP). BE trước (T004–T005), FE sau.

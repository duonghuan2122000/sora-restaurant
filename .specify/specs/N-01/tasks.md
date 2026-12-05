# Danh sách Task: Spike xác thực cho frontend tách riêng

**Mã PBI**: N-01
**Nguồn**: plan.md, spec.md, research.md, data-model.md, contracts/auth.md, quickstart.md

## Pha 1: Setup

- [X] T001 Chạy MariaDB cục bộ, tạo DB `sora_restaurant`, tạo `app/be/.env` từ `.env.example` (DATABASE_URL, FRONTEND_URL, key:generate) và xác nhận `cargo +stable build` chạy được trong `app/be`
- [X] T002 [P] Cài phụ thuộc FE (`npm install` trong `app/fe`), tạo `app/fe/.env` từ `.env.example`

## Pha 2: Foundational

- [X] T003 Tạo migration bảng `users` tối thiểu trong `app/be/database/migrations/` (theo `data-model.md`)
- [X] T004 Tạo model `User` (Authenticatable, skip password/remember_token khi serialize) tại `app/be/src/models/user.rs`, `app/be/src/models/mod.rs`, khai báo trong `app/be/src/lib.rs`
- [X] T005 Đăng ký session guard cho `User` trong `app/be/src/app.rs`, thêm `app/be/src/routes/web.rs` + `routes/mod.rs`, bật `.refresh_database()` trong `app/be/src/testing.rs`

## Pha 3: User Story 1 - Đăng nhập và gọi API cần đăng nhập từ giao diện tách riêng (Ưu tiên: P1)

**Mục tiêu**: đăng nhập, `me`, đăng xuất chạy cross-origin cùng site với cookie session.
**Tiêu chí kiểm thử độc lập**: kịch bản chấp nhận 1–5 của spec đạt (test BE + chạy tay FE↔BE có ảnh).

- [X] T006 [US1] Viết handler `/auth/csrf`, `/auth/login`, `/auth/me`, `/auth/logout` tại `app/be/src/http/handlers/auth.rs` và route trong `app/be/src/routes/web.rs`
- [X] T007 [US1] Cập nhật CORS (`app/be/src/config/cors.rs`) thêm path `auth/*`; xử lý CSRF cùng site nếu cần (`allow_same_site`) trong `app/be/src/app.rs`
- [X] T008 [US1] Viết test BE `app/be/tests/auth.rs`: chưa đăng nhập → 401, sai mật khẩu → 422, đăng nhập → `me` đúng, đăng xuất → 401, nguồn lạ không được CORS
- [X] T009 [P] [US1] Cập nhật `app/fe/src/lib/api.ts` (credentials include, đọc cookie `XSRF-TOKEN` gửi `X-XSRF-TOKEN`, nhận biết 401) và store `app/fe/src/stores/auth.ts`
- [X] T010 [US1] Tạo trang thử nghiệm `app/fe/src/views/AuthSpikeView.vue` + route trong `app/fe/src/router/` (đăng nhập, gọi me, đăng xuất)
- [X] T011 [P] [US1] Test Vitest cho `api.ts`/store tại `app/fe/src/__tests__/`
- [X] T012 [US1] Chạy BE + FE thật, kiểm thử tay luồng 1–5 và tải lại trang; chụp ảnh + ghi file test case vào `.specify/specs/N-01/evidence/`

## Pha 4: User Story 2 - Ghi kết luận vào tài liệu (Ưu tiên: P1)

**Mục tiêu**: người đọc docs biết phương án đã chốt và cách cấu hình.
**Tiêu chí kiểm thử độc lập**: mục kết luận đủ FR-006.

- [X] T013 [US2] Ghi kết luận (phương án, lý do, so sánh, cấu hình BE/FE/cookie, hướng dùng cho `/broadcasting/auth` ở N-05, rủi ro còn lại) vào `docs/yeu-cau-phi-chuc-nang.md` (cập nhật mục 7) và `docs/nghiep-vu.md` nếu cần

## Pha cuối: Polish & Cross-cutting

- [X] T014 `cargo fmt --check`, `cargo clippy --all-targets`, `cargo test` trong `app/be`
- [X] T015 [P] `npm run build`, `npm run test:unit`, `npm run lint` trong `app/fe`

## Sơ đồ phụ thuộc

Setup → Foundational → US1 → US2 (kết luận dựa trên kết quả thử nghiệm) → Polish.

## Chiến lược triển khai

- MVP: US1 (T001–T012). Nếu cookie cross-origin không chạy, chuyển sang token (ghi vào docs ở T013).
- Song song: T002 với T001; T009 và T011 với backend khi hợp đồng đã chốt.

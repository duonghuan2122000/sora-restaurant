# Danh sách Task: Đăng nhập và phiên làm việc nội bộ

**Mã PBI**: A-03
**Nguồn**: plan.md, spec.md

## Pha 1: Setup

- [x] T001 Xác nhận `app/fe` cài được phụ thuộc và `npm run test:unit` chạy được trước khi sửa (`app/fe/package.json`)

## Pha 2: Foundational

- [x] T002 Thêm `setUnauthorizedHandler` và gọi handler khi 401 (trừ đường dẫn `/auth/*`) trong `app/fe/src/lib/api.ts`
- [x] T003 Mở rộng store: kiểu `AuthUser` (phone, role, branches), `ready`, `init()`, `clear()`, `login(login, password)` gửi `{login, password}`, `logout()` xóa store trong `finally` tại `app/fe/src/stores/auth.ts`
- [x] T004 [P] Tạo `app/fe/src/router/guard.ts` gồm `safeRedirect`, `homeFor(user)`, `installAuthGuard(router)`

## Pha 3: User Story 1 - Đăng nhập và chặn route (Ưu tiên: P1)

**Mục tiêu**: người chưa đăng nhập bị chuyển tới `/login`, đăng nhập xong quay lại đúng trang.
**Tiêu chí kiểm thử độc lập**: mở `/admin` khi chưa đăng nhập → `/login?redirect=/admin` → đăng nhập đúng → `/admin`; sai → lỗi chung tiếng Việt.

- [x] T005 [P] [US1] Tạo `app/fe/src/views/LoginView.vue` (ô đăng nhập + mật khẩu, kiểm tra trống, khóa nút khi đang gửi, lỗi qua `useFormErrors`/`FieldError`, SCSS BEM `sora-login`)
- [x] T006 [P] [US1] Tạo `app/fe/src/router/auth.ts` (route `/login`, `meta.guestOnly`)
- [x] T007 [US1] Gắn `meta.requiresAuth` cho `app/fe/src/router/admin.ts` và `app/fe/src/router/kds.ts`; ghép `authRoutes` và gọi `installAuthGuard` trong `app/fe/src/router/index.ts`
- [x] T008 [P] [US1] Test guard và view: `app/fe/src/__tests__/auth-guard.spec.ts`, `app/fe/src/__tests__/login-view.spec.ts`

## Pha 4: User Story 2 - Đăng xuất và phiên hết hạn (Ưu tiên: P1)

**Mục tiêu**: đăng xuất xóa sạch store; 401 giữa chừng đưa về đăng nhập.
**Tiêu chí kiểm thử độc lập**: sau đăng xuất `user` là null, vào `/admin` bị chuyển về `/login`.

- [x] T009 [US2] Thêm tên người dùng và nút Đăng xuất vào thanh trên `app/fe/src/components/admin/AdminLayout.vue`; component `app/fe/src/components/LogoutButton.vue` dùng ở thanh trên admin và `views/placeholder/KdsHomeView.vue`
- [x] T010 [US2] Đăng ký handler 401 (xóa store, chuyển `/login?redirect=…`) trong `app/fe/src/main.ts`
- [x] T011 [P] [US2] Cập nhật test: `app/fe/src/__tests__/auth.spec.ts` (đổi sang `login`, đăng xuất xóa sạch kể cả lỗi mạng, init); handler 401 test trong `auth-guard.spec.ts`

## Pha cuối: Polish & Cross-cutting

- [x] T012 Chạy `npm run build`, `npm run test:unit`, `npm run lint`, `npm run format`; chụp ảnh `/login` ở 390/820/1280 và ghi `evidence/` (`test-cases.md`, `test-output.txt` (đã dọn), ảnh)
- [x] T013 Cập nhật `app/fe/CLAUDE.md` (mục đăng nhập/guard) và `docs/` nếu cần

## Sơ đồ phụ thuộc

T002, T003 → T005, T007, T009, T010. T004 → T007. T005, T006 → T007. T007 → T008. US2 cần US1 (có màn đăng nhập để quay về).

## Ví dụ chạy song song

- Sau T003: T004, T005, T006 chạy song song (khác file).
- T008 và T011 song song (khác file test).

## Chiến lược triển khai

- MVP: Pha 2 + US1. Sau đó US2, cuối cùng Polish.

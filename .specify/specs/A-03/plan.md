# Kế hoạch triển khai: Đăng nhập và phiên làm việc nội bộ

**Mã PBI**: A-03
**Hạng mục lộ trình**: A-03
**Liên kết spec**: .specify/specs/A-03/spec.md
**Ngày tạo**: 2026-12-05

## Ngữ cảnh kỹ thuật

| Hạng mục | Giá trị |
|---|---|
| Ngôn ngữ / Runtime | TypeScript, Vue 3 `<script setup>` |
| Thư viện chính | Pinia, vue-router 5, shadcn-vue (`Button`), SCSS BEM `sora-` |
| Lưu trữ | Chỉ trong bộ nhớ (Pinia). Phiên nằm ở cookie HttpOnly của máy chủ; khôi phục khi tải lại bằng `GET /auth/me` |
| Kiểm thử | Vitest + @vue/test-utils + jsdom |
| Ràng buộc | Dùng `web()`, `ApiError`, `useFormErrors`, `FieldError` đã có; mobile-first 390/820/1280 |

Không còn `NEEDS CLARIFICATION`.

## Kiểm tra theo hiến pháp dự án (`app/fe/CLAUDE.md`)

| Nguyên tắc | Tuân thủ? | Ghi chú |
|---|---|---|
| SCSS lồng, BEM tiền tố `sora-` | ✅ | `.sora-login`, `.sora-admin__user` |
| Gọi API qua `lib/api.ts`, lỗi theo N-12 | ✅ | `web()`; lỗi đăng nhập hiện bằng `useFormErrors` |
| Route tách theo bề mặt, `index.ts` chỉ ghép | ✅ | Thêm `router/auth.ts`; guard ở `router/guard.ts` |
| Không đổi quyết định đã chốt | ✅ | Không phân quyền theo vai trò ở FE |

## Giai đoạn 0 — Quyết định (research gộp)

- **Cookie phiên, không lưu token ở localStorage**: đăng xuất chỉ cần xóa store; không có gì để rò rỉ. Lý do: N-01 đã chốt cookie session. Phương án khác (JWT localStorage) bị loại.
- **Khôi phục phiên**: guard gọi `auth.init()` một lần (gọi `/auth/me`; 401 → coi là chưa đăng nhập; lỗi mạng → ném, hiện lỗi ở màn đăng nhập).
- **Xử lý 401 toàn cục**: `api.ts` thêm `setUnauthorizedHandler`; gọi khi 401 ở mọi đường dẫn trừ `/auth/*`. `main.ts` đăng ký handler: xóa store rồi chuyển về `/login?redirect=…`.
- **Đăng xuất**: luôn xóa store trong `finally`, dù máy chủ lỗi (FR-006).
- **Redirect an toàn**: chỉ nhận đường dẫn bắt đầu bằng `/` và không phải `//`, và không phải `/login`.
- **Trường đăng nhập**: A-01 nhận `{ login, password }` (đổi từ `email`).
- **Phạm vi chặn**: `/admin` và `/kds` có `meta.requiresAuth`; `/login` có `meta.guestOnly`.

## Giai đoạn 1 — Thiết kế

Mô hình: `AuthUser { id, name, email, phone, role, branches: {id, code, name, station}[] }` theo A-01. Không có hợp đồng mới ngoài `/auth/csrf`, `/auth/login`, `/auth/me`, `/auth/logout` (xem `.specify/specs/A-01/quickstart.md`).

Store `auth`: `user`, `ready`, `loading`; `init()`, `fetchUser()`, `login(login, password)`, `logout()`, `clear()`.

Trang chủ sau đăng nhập: `kitchen` → `/kds`, vai trò khác → `/admin`.

## Cấu trúc dự án dự kiến

```text
app/fe/src/
  lib/api.ts                  + setUnauthorizedHandler, gọi khi 401 (trừ /auth/*)
  stores/auth.ts              mở rộng kiểu, init/clear, logout luôn xóa
  router/auth.ts              route /login (guestOnly)
  router/guard.ts             installAuthGuard, safeRedirect, homeFor
  router/{admin,kds,index}.ts meta.requiresAuth; ghép route + guard
  views/LoginView.vue         form đăng nhập
  components/admin/AdminLayout.vue   tên người dùng + nút Đăng xuất
  layouts/KdsLayout.vue       nút Đăng xuất ở slot actions
  main.ts                     đăng ký handler 401
  views/AuthSpikeView.vue     giữ nguyên (tương thích chữ ký login)
  __tests__/auth.spec.ts, auth-guard.spec.ts, login-view.spec.ts, api-error.spec.ts
```

## Rủi ro

- Đổi tên trường `email` → `login` trong store làm test cũ phải sửa.
- Mất mạng lúc `init()`: không được kẹt trắng trang; guard bắt lỗi và cho vào màn đăng nhập.

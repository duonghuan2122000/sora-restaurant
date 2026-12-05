# Kế hoạch triển khai: Router theo bề mặt và chế độ sáng/tối

**Mã PBI**: N-15
**Liên kết spec**: .specify/specs/N-15/spec.md
**Ngày tạo**: 2026-12-05

## Ngữ cảnh kỹ thuật

- Ngôn ngữ / Runtime: TypeScript, Vue 3, vue-router 4
- Framework / Thư viện chính: Tailwind v4 (đã có biến `.dark` + `@custom-variant dark` trong `main.css`), shadcn-vue, SCSS BEM `sora-`
- Lưu trữ dữ liệu: `localStorage` khóa `sora-theme`
- Kiểm thử: Vitest + jsdom (`npm run test:unit`), `npm run build`, `npm run lint`
- Ràng buộc khác: không thêm dependency

## Kiểm tra theo hiến pháp dự án

Không có `.specify/memory/constitution.md`. Đối chiếu `app/fe/CLAUDE.md`: CSS SCSS/BEM `sora-`, mobile-first; không đụng quyết định nghiệp vụ.

## Giai đoạn 0 — Kết quả nghiên cứu

Không có NEEDS CLARIFICATION nên không tạo `research.md`. Quyết định: tự viết composable `useTheme` (không thêm `@vueuse/core`); chống nháy bằng script nội tuyến nhỏ trong `index.html` đặt class `dark` trước khi vẽ; test logic qua hàm thuần `resolveTheme` + `applyTheme`.

## Giai đoạn 1 — Thiết kế

Không có mô hình dữ liệu hay hợp đồng API. Kiểu `ThemeMode = 'light' | 'dark' | 'system'`.

## Cấu trúc dự án dự kiến

- `app/fe/src/router/index.ts`: ghép `customerRoutes`, `adminRoutes`, `kdsRoutes`, route spike, `/:pathMatch(.*)*` -> NotFound.
- `app/fe/src/router/customer.ts` (`/m/...`), `admin.ts` (`/admin`), `kds.ts` (`/kds`): mỗi file export `RouteRecordRaw[]`.
- `app/fe/src/views/placeholder/{CustomerHomeView,AdminHomeView,KdsHomeView}.vue`, `NotFoundView.vue`: trang tạm.
- `app/fe/src/lib/theme.ts` (hàm thuần + `useTheme`), `app/fe/src/components/ThemeToggle.vue`.
- `app/fe/index.html`: script chống nháy; `main.ts` khởi tạo theme.
- `app/fe/src/__tests__/router.spec.ts`, `theme.spec.ts`.
- Cập nhật `app/fe/CLAUDE.md`, `docs/lo-trinh.md`.

## Rủi ro & ngoại lệ có lý do

- Script nội tuyến trong `index.html` trùng logic với `theme.ts`; chấp nhận để tránh nháy màu.

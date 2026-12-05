# Kế hoạch triển khai: Layout quản trị

**Mã PBI**: N-17
**Liên kết spec**: .specify/specs/N-17/spec.md
**Ngày tạo**: 2026-12-05

## Ngữ cảnh kỹ thuật

- Vue 3 + TS, vue-router 4, Tailwind v4 + shadcn-vue (Button), icon `lucide-vue-next`, SCSS BEM `sora-`.
- Kiểm thử: Vitest + jsdom + @vue/test-utils. Không thêm dependency.
- Breakpoint: 768px (`md`) là ngưỡng thanh bên cố định.

## Kiểm tra theo hiến pháp dự án

Không có constitution. Tuân thủ `app/fe/CLAUDE.md` (SCSS BEM `sora-`, mobile-first, 390/820/1280).

## Giai đoạn 0/1

Không có NEEDS CLARIFICATION, không có dữ liệu/API. Quyết định: thanh bên dạng drawer viết bằng CSS (không thêm component Sheet); danh sách mục ở `lib/admin-nav.ts`; mục không resolve được route thì render mờ (`aria-disabled`).

## Cấu trúc dự kiến

- `app/fe/src/lib/admin-nav.ts`: `adminNav`.
- `app/fe/src/components/admin/AdminLayout.vue`: khung (thanh bên, thanh trên, `RouterView`).
- `app/fe/src/router/admin.ts`: route cha `/admin` dùng `AdminLayout`, con `admin-home`.
- `app/fe/src/views/placeholder/AdminHomeView.vue`: nội dung tạm trong khung.
- `app/fe/src/__tests__/admin-layout.spec.ts`: test.

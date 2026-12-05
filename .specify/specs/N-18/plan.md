# Kế hoạch triển khai: Layout KDS toàn màn hình

**Mã PBI**: N-18
**Liên kết spec**: .specify/specs/N-18/spec.md

## Ngữ cảnh kỹ thuật

Vue 3, vue-router, Tailwind v4 (biến màu `.dark`), SCSS BEM `sora-`. Không thêm dependency.

## Quyết định

Ép nền tối bằng class `dark` đặt trên gốc layout (biến màu của `.dark` áp dụng cho phần tử con). Layout là route cha của `/kds` với `RouterView` (hoặc slot) ở vùng nội dung và slot `actions` ở đầu trang. Gốc layout phải là một phần tử duy nhất (không comment HTML ở gốc).

## Cấu trúc

- `app/fe/src/layouts/KdsLayout.vue` (mới)
- `app/fe/src/router/kds.ts` (route cha + children)
- `app/fe/src/views/placeholder/KdsHomeView.vue` (bỏ khung riêng)
- `app/fe/src/__tests__/kds-layout.spec.ts`

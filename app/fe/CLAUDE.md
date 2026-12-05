# Frontend — `app/fe`

Xem `CLAUDE.md` ở gốc repo cho tổng quan dự án, nghiệp vụ và quyết định đã chốt; `wiki/index.md` cho tri thức sâu hơn.

- Vue 3 + TypeScript + vue-router + Pinia + Vitest; Tailwind CSS v4; **shadcn-vue** (`components.json`: style new-york, màu neutral, icon lucide). Component UI ở `src/components/ui/`.
- CSS viết bằng **SCSS**, dùng **nested class**, đặt tên theo chuẩn **BEM** và **bắt đầu bằng `sora-`** (ví dụ: `.sora-menu-card`, `.sora-menu-card__title`, `.sora-menu-card--active`).
- Gọi backend qua `src/lib/api.ts` (`VITE_API_URL`); WebSocket qua `src/lib/echo.ts` (Laravel Echo + pusher-js, broadcaster `reverb`).
- Giao diện **mobile-first**, phải dùng tốt ở ~390px (điện thoại), ~820px (iPad), ≥1280px (laptop). Tham khảo `prototype/index.html` (gốc repo).
- Lệnh:

```sh
cd app/fe
cp .env.example .env
npm install
npm run dev
npm run build        # gồm type-check
npm run test:unit
npm run lint
npm run format
```

- Thêm component: `npx shadcn-vue@latest add <tên>`.
- Nếu `npm install` (npm 10) lỗi `Cannot read properties of null (reading 'edgesOut')`, dùng `npx npm@11 install`.

## Trước khi báo xong

- `npm run build`, `npm run test:unit`, `npm run lint` đều qua.
- Thay đổi nghiệp vụ/công nghệ đã phản ánh vào `docs/` (gốc repo).

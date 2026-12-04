# Sora Restaurant — Frontend

Vue 3 (tạo bằng `create-vue`) + shadcn-vue + Tailwind CSS v4. Ứng dụng tách riêng, gọi API của backend trong `../be`.

## Chạy

```sh
cp .env.example .env   # sửa VITE_API_URL nếu backend không chạy ở localhost:8000
npm install
npm run dev
```

| Lệnh | Việc |
| --- | --- |
| `npm run dev` | Chạy dev server |
| `npm run build` | Kiểm tra kiểu + build ra `dist/` |
| `npm run test:unit` | Chạy test (Vitest) |
| `npm run lint` | oxlint + ESLint |
| `npm run format` | Prettier |

Cần Node `^22.18` hoặc `>=24.12`.

## Cấu trúc

| Đường dẫn | Nội dung |
| --- | --- |
| `src/lib/api.ts` | Hàm `api()` gọi `${VITE_API_URL}/api/...` |
| `src/lib/echo.ts` | `createEcho()` kết nối Laravel Reverb qua Laravel Echo (chưa dùng) |
| `src/lib/utils.ts` | Hàm `cn()` của shadcn-vue |
| `src/components/ui/` | Component shadcn-vue |
| `components.json` | Cấu hình shadcn-vue (style new-york, màu neutral, icon lucide) |

## Thêm component shadcn-vue

```sh
npx shadcn-vue@latest add card dialog
```

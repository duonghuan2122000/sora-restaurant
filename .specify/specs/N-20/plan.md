# Kế hoạch triển khai: CI frontend

**Mã PBI**: N-20

- Thêm `.github/workflows/fe.yml` (GitHub Actions), trigger `pull_request` và `push` lên `main`, lọc `paths` theo `app/fe/**`.
- `working-directory: app/fe`; `actions/setup-node@v4` Node 24 + cache npm theo `package-lock.json`; `npm ci`.
- Các bước: `npx oxlint .`, `npx eslint .` (không `--fix`, khác script `npm run lint`), `npm run build` (gồm `vue-tsc`), `npx vitest run`.
- `concurrency` hủy lượt chạy cũ của cùng ref.
- Kiểm chứng: chạy đúng chuỗi lệnh đó cục bộ, lưu log ở `evidence/`. Không chạy được Actions thật trong môi trường này; sẽ thấy khi mở PR.

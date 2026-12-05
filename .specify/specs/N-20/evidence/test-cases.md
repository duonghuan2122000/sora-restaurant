# Test case N-20 (T003)

Môi trường: Node v22.23.5, `app/fe`, sau `npm ci`. Log: `test-output.txt`.

| Bước | Lệnh | Expected | Actual |
|------|------|----------|--------|
| Build + type-check | `npm run build` | exit 0 | PASS |
| Test | `npx vitest run` | 6 file, 30 test qua | PASS (30/30) |
| Lint | `npx oxlint .` và `npx eslint .` | exit 0, không sửa file | PASS |

Chưa kiểm chứng được: lượt chạy thật trên GitHub Actions (xem trên PR). Workflow dùng Node 24 theo `engines`; chạy cục bộ bằng Node 22.

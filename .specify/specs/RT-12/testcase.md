# Test case RT-12

| # | Kịch bản | Kết quả |
|---|---|---|
| 1 | Lần kết nối đầu (`connecting`→`connected`) không tải lại | Qua |
| 2 | `offline` → `connecting` → `connected` gọi `reload` đúng 1 lần | Qua |
| 3 | `connected` lặp lại không gọi thêm | Qua |
| 4 | Sau unmount không gọi `reload` | Qua |

Test: `app/fe/src/__tests__/useResyncOnReconnect.spec.ts`. Toàn bộ vitest 834/834 qua; eslint (không --fix) và vue-tsc sạch. Log: `evidence/`.

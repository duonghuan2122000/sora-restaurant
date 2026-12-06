# Test case RT-03

Test: `app/fe/src/__tests__/useEcho.spec.ts` (log: `vitest.log`, `build.log`, `lint.log`).

| # | Kịch bản | Kết quả |
|---|----------|---------|
| 1 | `mapState`: connected/connecting/offline (unavailable, failed, disconnected) | Đạt |
| 2 | Hai component dùng chung 1 instance Echo (`createEcho` gọi 1 lần) | Đạt |
| 3 | Pusher báo `unavailable` -> banner "Mất kết nối" hiện; `connected` -> ẩn | Đạt |
| 4 | Chỉ `disconnect` khi component cuối rời | Đạt |

Toàn bộ FE: 39 file, 278 test đạt; `npm run build` và `npm run lint` qua.

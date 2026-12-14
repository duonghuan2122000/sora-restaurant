# Kế hoạch: RT-12

- Thêm `app/fe/src/composables/useResyncOnReconnect.ts`: `watch(useEchoState(), ...)`; cờ `wasOffline` bật khi `offline`, khi về `connected` mà cờ bật thì gọi `reload()` và tắt cờ. `watch` gắn trong setup nên tự dừng khi component unmount.
- Tái dùng `useEchoState()` của RT-03 (không tạo kết nối mới).
- Test: `app/fe/src/__tests__/useResyncOnReconnect.spec.ts`, mock `@/lib/echo` như `useEcho.spec.ts`.
- Rủi ro: `connecting` giữa `offline` và `connected` (pusher thử lại) không được xóa cờ.

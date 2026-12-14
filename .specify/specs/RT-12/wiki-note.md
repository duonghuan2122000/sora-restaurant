# Wiki note: RT-12 — Đồng bộ lại dữ liệu sau khi nối lại

- Đã làm: `useResyncOnReconnect(reload)` gọi hàm tải lại của màn mỗi lần Echo về `connected` sau khi đã `offline` (BR-12); lần kết nối đầu không gọi.
- File chính: `app/fe/src/composables/useResyncOnReconnect.ts`, test `app/fe/src/__tests__/useResyncOnReconnect.spec.ts`.
- Quyết định: tái dùng `useEchoState()` của RT-03; trạng thái `connecting` xen giữa không xóa cờ; từng màn (RT-04..RT-08) tự truyền hàm tải lại của mình.
- Trang wiki nên cập nhật: `wiki/cong-nghe/thoi-gian-thuc.md`.

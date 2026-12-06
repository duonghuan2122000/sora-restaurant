# Wiki note: RT-03 — Composable Echo dùng chung + trạng thái kết nối

- Đã làm: `useEcho()` chia sẻ một instance Echo (đếm tham chiếu, đóng khi component cuối rời), phơi `state` (`connecting|connected|offline`) theo `state_change` của pusher-js; `ConnectionBanner` hiện "Mất kết nối" (BR-12).
- File chính: `app/fe/src/composables/useEcho.ts`, `app/fe/src/components/ConnectionBanner.vue`, test `app/fe/src/__tests__/useEcho.spec.ts`.
- Quyết định: tự nối lại dùng cơ chế pusher-js sẵn có; đồng bộ lại dữ liệu sau nối lại do từng màn RT-04..RT-08 làm; banner chưa gắn vào layout nào.
- Trang wiki nên cập nhật: `wiki/cong-nghe/thoi-gian-thuc.md`, và mục FE trong `app/fe/CLAUDE.md` nếu muốn.

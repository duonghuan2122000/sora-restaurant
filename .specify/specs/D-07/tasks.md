# Danh sách việc: D-07

- [X] T001 Viết test `app/fe/src/__tests__/qr.spec.ts` (qrUrl, SVG chứa `<svg`, PNG data URL) và mở rộng `app/fe/src/__tests__/table-view.spec.ts` (đổi QR có confirm, hủy confirm không gọi API, lỗi API)
- [X] T002 Thêm `qrUrl`, `rotateTableQr` vào `app/fe/src/lib/tables.ts`
- [X] T003 Tạo `app/fe/src/lib/qr.ts`
- [X] T004 Sửa `app/fe/src/views/admin/TableListView.vue` thêm nút Tải PNG/SVG/Đổi QR
- [X] T005 Chạy `npx vitest run`, `npm run build`, `npm run lint` trong `app/fe/`, log vào `.specify/specs/D-07/evidence/`
- [X] T006 Ghi `.specify/specs/D-07/evidence/testcases.md` và `wiki-note.md`

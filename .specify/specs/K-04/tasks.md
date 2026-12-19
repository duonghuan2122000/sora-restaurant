# Danh sách task: K-04 Bấm chuyển trạng thái + nút Hoàn tác 10 giây

**Mã PBI**: K-04
**Nguồn**: plan.md, spec.md

## Pha 1: Setup

- [x] T001 Thêm kiểu `MovedResult` và 3 hàm `markItemReady`, `markBatchReady`, `undoReady` (gửi `?station=` khi có) vào `app/fe/src/lib/kdsCards.ts`

## Pha 2: User Story 1 - Bấm chuyển trạng thái một món hoặc cả thẻ (Ưu tiên: P1)

**Mục tiêu**: Bếp bấm "Sẵn sàng" trên món hoặc cả thẻ; món rời bảng, có thanh Hoàn tác 10 giây.
**Tiêu chí kiểm thử độc lập**: test Vitest mount `KdsBoardView` với API giả lập.

- [x] T002 [US1] Thêm nút "Sẵn sàng" từng món và "Sẵn sàng cả thẻ" + cờ khóa khi gửi + xử lý thành công/xung đột/lỗi trong `app/fe/src/views/kds/KdsBoardView.vue`
- [x] T003 [US1] Thêm thanh Hoàn tác 10 giây (đếm ngược, tự đóng, gọi `undoReady` rồi `load()`, dọn timer khi unmount) trong `app/fe/src/views/kds/KdsBoardView.vue`
- [x] T004 [P] [US1] Bổ sung test API + thao tác chuyển/hoàn tác/hết giờ/lỗi/xung đột vào `app/fe/src/__tests__/kds-board.spec.ts`

## Pha cuối: Polish & Cross-cutting

- [x] T005 Chạy `npm run build`, `npm run test:unit`, `npm run lint` trong `app/fe`
- [x] T006 Ghi `.specify/specs/K-04/evidence/testcases.md`, cập nhật `app/fe/CLAUDE.md`, ghi `.specify/specs/K-04/wiki-note.md`

## Sơ đồ phụ thuộc

T001 → T002 → T003 → T005 → T006; T004 sau T001–T003 (cùng file test nhưng cần API/UI xong để mô tả).

## Chiến lược triển khai

- MVP: User Story 1 (toàn bộ hạng mục).

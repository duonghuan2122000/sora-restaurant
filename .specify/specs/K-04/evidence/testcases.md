# Test case K-04 — Bấm chuyển trạng thái + nút Hoàn tác 10 giây

Môi trường: Vitest (jsdom), mock API K-03. Không chụp ảnh giao diện: không có BE chạy kèm dữ liệu đăng nhập + đơn mẫu (FE-only, cùng cách làm K-02); hành vi UI xác minh bằng test mount `KdsBoardView`.

Kết quả chạy (2026-12-19):

- `vitest run src/__tests__/kds-board.spec.ts src/__tests__/kds-actions.spec.ts`: 2 file / 17 test qua (toàn bộ FE: 77 file / 488 test qua).
- `npm run build`: qua (gồm type-check).
- `oxlint` + `eslint` trên 4 file K-04: sạch.

| Mã | Mô tả | Test | Input → Expected | Kết quả |
|---|---|---|---|---|
| TC-01 | Bếp bấm "Sẵn sàng" một món | `kds-board.spec.ts` | Món 1 của thẻ 7 → gọi `markItemReady(2, 1, undefined)`, món rời thẻ, thanh Hoàn tác hiện `(10s)` | Qua |
| TC-02 | "Sẵn sàng cả thẻ" với manager | `kds-board.spec.ts` | Bấm cả thẻ 7 → `markBatchReady(2, 7, 'kitchen')`, thẻ biến mất, nhãn "cả thẻ" | Qua |
| TC-03 | Hoàn tác trong 10 giây | `kds-board.spec.ts` | Bấm Hoàn tác → `undoReady(2, [1], undefined)`, tải lại bảng, món hiện lại, ẩn thanh | Qua |
| TC-04 | Hết 10 giây tự đóng | `kds-board.spec.ts` | Đồng hồ giả: t=5s còn `(5s)`, t=10s thanh mất, không gọi `undoReady` | Qua |
| TC-05 | Xung đột 409 | `kds-board.spec.ts` | Lỗi 409 `item_not_cooking` → hiện thông báo, ẩn Hoàn tác, tải lại bảng | Qua |
| TC-06 | Chế độ Gộp món | `kds-board.spec.ts` | Bật Gộp món → không có nút chuyển trạng thái | Qua |
| TC-07 | URL/body API K-03 | `kds-actions.spec.ts` | Bếp không `?station`; manager gửi `?station=bar`; undo gửi body `{"ids":[1,2]}` | Qua |

# K-04 wiki note

- Đã làm (FE): màn KDS `/kds` bấm "Sẵn sàng" từng món hoặc "Sẵn sàng cả thẻ" (gọi API K-03), hiện thanh Hoàn tác đếm ngược 10 giây; bấm Hoàn tác gọi `undoReady` rồi tải lại bảng.
- File chính: `app/fe/src/lib/kdsCards.ts` (`markItemReady`, `markBatchReady`, `undoReady`), `app/fe/src/views/kds/KdsBoardView.vue`, test `app/fe/src/__tests__/kds-board.spec.ts`, `kds-actions.spec.ts`; ghi chú `app/fe/CLAUDE.md`.
- Quyết định: một cửa sổ Hoàn tác duy nhất cho thao tác gần nhất; hết 10 giây tự đóng (giới hạn thời gian ở FE, BE không giới hạn); thành công khi chuyển thì bỏ món khỏi bảng ngay, hoàn tác thành công thì tải lại; 409/404 hiện lỗi + đóng Hoàn tác + tải lại; chế độ Gộp món không có nút chuyển trạng thái; bếp không gửi `?station`, owner/manager gửi trạm đang chọn.
- Wiki nên cập nhật: lane K (KDS) — K-04, tiến độ lộ trình `✅ K-04`.

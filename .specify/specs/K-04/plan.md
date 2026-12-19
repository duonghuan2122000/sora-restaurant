# Kế hoạch K-04

**Mã PBI**: K-04
**Liên kết spec**: `.specify/specs/K-04/spec.md`
**Ngày tạo**: 2026-12-19
**Phạm vi**: FE (chế độ gọn — 1 làn, ≤3 giờ, không còn điểm cần làm rõ).

## Ngữ cảnh kỹ thuật

- Vue 3 + TypeScript, Vitest; gọi K-03 bằng `web()` trong `src/lib/api.ts`.
- Hợp đồng K-03: `POST /branches/{b}/kitchen/items/{id}/ready`, `POST /branches/{b}/kitchen/batches/{id}/ready`, `POST /branches/{b}/kitchen/items/undo` body `{"ids":[...]}`; bếp không gửi `?station`, owner/manager gửi `?station=`. Lỗi 404/409/422 theo quy ước N-12.

## Quyết định kỹ thuật

- Thêm 3 hàm gọi API vào `app/fe/src/lib/kdsCards.ts` (tái dùng file K-02): `markItemReady`, `markBatchReady`, `undoReady`; tham số `station` chỉ gửi khi không phải bếp.
- Trạng thái hoàn tác trong `KdsBoardView.vue`: một cửa sổ duy nhất `{ ids, label }` + hạn `Date.now() + 10_000`, cập nhật đếm ngược mỗi giây, tự đóng khi hết; làm thao tác mới thì thay cửa sổ cũ.
- Thành công khi chuyển: bỏ món (hoặc cả thẻ) khỏi `cards` ngay; hoàn tác thành công: gọi `load()` để đồng bộ lại với máy chủ.
- 409/404 khi chuyển/hoàn tác: hiện `problem`, đóng cửa sổ hoàn tác, `load()`.
- Chế độ Gộp món không có nút chuyển trạng thái.
- DB không đổi; không chạm BE.

## File sẽ sửa/thêm

- `app/fe/src/lib/kdsCards.ts` — 3 hàm API + kiểu `MovedResult`.
- `app/fe/src/views/kds/KdsBoardView.vue` — nút "Sẵn sàng" từng món, "Sẵn sàng cả thẻ", thanh Hoàn tác 10 giây.
- `app/fe/src/__tests__/kds-board.spec.ts` — test API + thao tác chuyển/hoàn tác/hết giờ/lỗi.
- `app/fe/CLAUDE.md` — mục KDS ghi K-04.
- `.specify/specs/K-04/evidence/testcases.md`, `wiki-note.md`.

## Rủi ro & BR liên quan

- BR mục 6 "Màn hình bếp (KDS)": bấm từng món hoặc cả thẻ Đang làm → Sẵn sàng; Hoàn tác trong 10 giây.
- Rủi ro: đồng hồ đếm ngược chạy cùng thăm dò 30 giây — thăm dò không được reset thanh Hoàn tác (chỉ cập nhật `cards`/`now`).
- Rủi ro: bấm đúp gây 409 — khóa nút bằng cờ đang gửi.

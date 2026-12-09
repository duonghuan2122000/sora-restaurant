# Kế hoạch: D-07 (chế độ gọn, FE một làn)

## File
- `app/fe/src/lib/tables.ts`: thêm `qrUrl(origin, branchCode, token)`, `rotateTableQr(branchId, tableId)`.
- `app/fe/src/lib/qr.ts` (mới): `qrSvgString(url)`, `qrPngDataUrl(url)` (dùng `qrcode`), `downloadQr(table, branchCode, format)` tạo thẻ `<a download>`.
- `app/fe/src/views/admin/TableListView.vue`: thêm nút Tải PNG/SVG/Đổi QR mỗi bàn; trạng thái đang đổi; thông báo.
- `app/fe/package.json`: thêm `qrcode`, `@types/qrcode`.
- Test: `app/fe/src/__tests__/qr.spec.ts`, mở rộng `table-view.spec.ts`.

## Quyết định
- Token chỉ dùng để dựng URL tại client; không hiển thị thô.
- Đổi QR: confirm -> gọi API -> thay bàn trong `tables` theo kết quả.

## Rủi ro
- BR-04: đổi QR thu hồi token cũ ngay; cảnh báo rõ phải in lại.

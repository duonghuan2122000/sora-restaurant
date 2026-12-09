# Wiki note — D-07: Tải QR PNG/SVG + đổi QR

- Đã làm: màn bàn có nút Tải PNG, Tải SVG, Đổi QR cho từng bàn.
- File chính: `app/fe/src/lib/qr.ts` (sinh/tải QR bằng thư viện `qrcode`), `app/fe/src/lib/tables.ts` (`qrUrl`, `rotateTableQr` gọi D-06), `app/fe/src/views/admin/TableListView.vue`.
- Quyết định: thêm dependency `qrcode` + `@types/qrcode`; URL = `window.location.origin/m/<mã-chi-nhánh>/<token>`; đổi QR xác nhận bằng `window.confirm`; file `qr-<tên bàn>.png|svg`.
- Ngoài phạm vi: PDF hàng loạt (D-08), QR chung (D-09).
- Wiki nên cập nhật: `wiki/nghiep-vu/*` mục quản lý bàn & QR; `wiki/cong-nghe/*` phần FE làn D.

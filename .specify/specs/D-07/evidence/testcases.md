# Test case D-07

- `qr.spec.ts`: qrUrl dựng `/m/<mã-chi-nhánh>/<token>`; sinh SVG chứa `<svg`; sinh PNG data URL.
- `table-view.spec.ts`: đổi QR hủy confirm không gọi API; xác nhận gọi `rotateTableQr(2, 1)` và báo thành công; lỗi API hiện thông báo.
- Kết quả: vitest toàn bộ 44 file/307 test qua (xem `vitest.log`), build + lint qua (`build-lint.log`).

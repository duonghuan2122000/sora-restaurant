# Ca kiểm thử C-07

Test: `app/fe/src/__tests__/menu-item-form.spec.ts`. Kết quả: `test-output.txt` (39 file, 285 test qua; lint và build qua). Không chụp ảnh giao diện (không có trình duyệt trong môi trường chạy).

| Kịch bản | Test |
| --- | --- |
| 2, 3 | thiếu tên/danh mục/giá sai; giá gốc ≤ giá bán; mô tả > 300 và giờ lẻ cặp; không gửi khi thiếu trường |
| 4 | payload giá số nguyên, ô trống thành null; tạo món phát `saved` |
| 5 | sửa món gọi `updateMenuItem` |
| 6 | lỗi 422 hiện dưới ô |

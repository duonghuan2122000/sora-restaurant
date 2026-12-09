# Ghi chú wiki: F-10

- Đã làm: hàm thuần tính giá dòng giỏ và khóa gộp dòng (nghiệp vụ mục 3, "Chọn món & tùy chọn").
- File chính: `app/fe/src/lib/cartLine.ts`, test `app/fe/src/__tests__/cart-line.spec.ts`.
- Quyết định: khóa gộp = JSON của `[itemId, variantId, topping sắp xếp, note.trim()]`; ghi chú phân biệt hoa/thường; thứ tự topping không ảnh hưởng.
- F-11 (store giỏ) dùng `lineKey` làm khóa dòng và `lineTotal` để hiển thị; đổi định dạng khóa cần migrate giỏ đã lưu.
- Trang wiki nên cập nhật: trang FE menu khách/giỏ hàng (trong `wiki/cong-nghe/` hoặc `wiki/nghiep-vu/`), lộ trình F-10 ✅.

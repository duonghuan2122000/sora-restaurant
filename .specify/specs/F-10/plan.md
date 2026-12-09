# Kế hoạch: F-10

- Thêm `app/fe/src/lib/cartLine.ts` (hàm thuần, không phụ thuộc Vue/API) và test `app/fe/src/__tests__/cart-line.spec.ts`.
- Quyết định: khóa = JSON.stringify([itemId, variantId, topping đã sort, note.trim()]) để tránh va chạm do ký tự phân cách; ghi chú phân biệt hoa/thường.
- Rủi ro: F-11 sẽ lưu khóa này (BR-12); đổi định dạng sau này cần migrate giỏ đã lưu.

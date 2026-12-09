# Ghi chú wiki: F-11

- Đã làm: store Pinia giỏ hàng khách, test unit.
- File chính: `app/fe/src/stores/cart.ts`, `app/fe/src/__tests__/cart-store.spec.ts`; dùng `lineKey` của F-10.
- Quy tắc: gộp dòng theo `lineKey`; qty ≤ 0 xóa dòng; tối đa 99/dòng; giỏ không giữ giá.
- Lưu `localStorage` khóa `sora-cart` (BR-12), một giỏ cho thiết bị; dữ liệu hỏng bị bỏ qua.
- Trang wiki nên cập nhật: trang FE khách / giỏ hàng (trong `wiki/cong-nghe/`), lộ trình F-11.

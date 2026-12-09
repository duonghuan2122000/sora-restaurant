# Đặc tả: Store giỏ hàng

**Mã PBI**: F-11
**Hạng mục lộ trình**: F-11
**Phạm vi**: FE · 3 giờ · phụ thuộc F-10 · Tiêu chí: tải lại không mất (BR-12); test unit

## Yêu cầu
- Store Pinia `cart` giữ danh sách dòng: itemId, variantId, toppingIds, note, qty (không giữ giá; giá hiển thị tính lại từ menu, server tính lại khi gửi đơn).
- `add(selection, qty)`: cùng `lineKey` (F-10) thì cộng dồn qty, khác thì thêm dòng.
- `setQty(key, qty)`: qty ≤ 0 xóa dòng. `remove(key)`, `clear()`. `count` = tổng qty.
- Lưu vào `localStorage` mỗi lần đổi; khởi tạo đọc lại (BR-12: giỏ lưu trên máy, tải lại không mất). Dữ liệu hỏng/không lưu được thì bỏ qua êm.
- Ngoài phạm vi: màn giỏ (F-12), gửi đơn, đồng bộ giá.

## Quyết định tự chọn
- Dùng `localStorage` (sống qua đóng tab) thay vì sessionStorage; một giỏ duy nhất cho thiết bị.
- `qty` tối đa 99 mỗi dòng.

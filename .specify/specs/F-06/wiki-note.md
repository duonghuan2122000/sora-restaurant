# Ghi chú wiki: F-06

- Đã làm: thanh danh mục dính + cuộn tới danh mục trên trang khách `/m` (dữ liệu giả F-04).
- File chính: `app/fe/src/components/customer/CategoryBar.vue` (prop `categories`, `modelValue`, phát `select`), `app/fe/src/views/placeholder/CustomerHomeView.vue` (mục `id="sora-cat-<id>"`, `scrollIntoView`, IntersectionObserver cập nhật danh mục active), test `app/fe/src/__tests__/categoryBar.spec.ts`.
- Quyết định: danh mục rỗng bị ẩn; sticky top:0 theo vùng cuộn `.sora-customer__body` của CustomerLayout; `scroll-margin-top: 52px` chừa chỗ cho thanh.
- Trang wiki nên cập nhật: trang prototype/FE menu khách; lộ trình (F-06 ✅, checklist mục 10).

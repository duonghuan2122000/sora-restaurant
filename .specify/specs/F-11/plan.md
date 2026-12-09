# Kế hoạch: F-11

- Thêm `app/fe/src/stores/cart.ts` (Pinia setup store, mẫu như `customerSession.ts`), dùng `lineKey` từ `@/lib/cartLine`.
- Dòng lưu `{ key, itemId, variantId, toppingIds, note, qty }`; `note` trim khi thêm.
- `watch(lines, deep)` ghi localStorage; `restore()` lọc dòng sai kiểu.
- Test: `app/fe/src/__tests__/cart-store.spec.ts` (gộp dòng, khác ghi chú, sửa/xóa, tải lại).
- Rủi ro: BR-12 chỉ yêu cầu lưu máy; không đồng bộ server.

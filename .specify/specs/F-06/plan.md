# Kế hoạch: F-06
- `app/fe/src/components/customer/CategoryBar.vue`: prop `categories`, `modelValue` (id đang chọn), phát `select`; nút BEM `sora-category-bar`, `position: sticky; top: 0`, cuộn ngang, `scrollIntoView` nút active.
- `app/fe/src/views/placeholder/CustomerHomeView.vue`: dựng các mục `id="sora-cat-<id>"` từ `fakeCustomerMenu` (bỏ danh mục rỗng), cuộn bằng `scrollIntoView` + `scroll-margin-top`; IntersectionObserver (nếu có) cập nhật danh mục active.
- Test `app/fe/src/__tests__/categoryBar.spec.ts`.
- Rủi ro: vùng cuộn là `.sora-customer__body` của layout, nên sticky top:0 tính theo vùng này.

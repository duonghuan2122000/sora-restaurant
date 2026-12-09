# Kế hoạch: F-05
- `app/fe/src/lib/customerMenu.ts`: thêm type `MenuHeader` + `fakeMenuHeader`.
- `app/fe/src/components/customer/MenuHeader.vue`: component thuần theo prop (BEM `sora-menu-header`).
- `app/fe/src/views/placeholder/CustomerHomeView.vue`: gắn header, chi nhánh/bàn lấy từ phiên quét, phần còn lại dữ liệu giả.
- Test `app/fe/src/__tests__/menuHeader.spec.ts`.

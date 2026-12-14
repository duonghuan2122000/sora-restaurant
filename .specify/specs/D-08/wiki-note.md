# D-08 — In hàng loạt standee A6 (ghi chú wiki)

- Chỉ FE: `app/fe/src/lib/standee.ts` dựng HTML (CSS `@page A6`, mỗi bàn một trang: logo/tên thương hiệu, chi nhánh, tên bàn, QR, dòng hướng dẫn) rồi mở cửa sổ `window.print()`. Không thêm dependency, không đụng BE.
- Nút "In standee A6" ở `TableListView.vue`, chỉ in bàn đang bật; thương hiệu lấy qua `fetchBrand` (lỗi thì bỏ logo).
- Quyết định: chế độ gọn, bỏ spec/plan/tasks đầy đủ; test `standee.spec.ts`.

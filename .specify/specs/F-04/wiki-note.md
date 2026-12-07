# Ghi chú wiki: F-04 — Type + dữ liệu giả menu khách

- Đã làm: thêm type FE (`MenuItem`, `MenuCategory`, `CustomerMenu`) phản chiếu đúng hợp đồng JSON của `GET /api/customer/sessions/{token}/menu` (E-11: `{categories:[{id,name,items:[{id,category_id,name,price,compare_price,station,sold_out}]}]}`), kèm dữ liệu giả `fakeCustomerMenu` (2 danh mục, có món `sold_out`, có cả `compare_price` số và `null`) để các hạng mục FE sau (F-05…F-12) dựng UI menu khách mà chưa cần nối API thật.
- File code chính: `app/fe/src/lib/customerMenu.ts` (type + dữ liệu giả); test `app/fe/src/__tests__/customer-menu.spec.ts`.
- Quyết định/quy tắc mới: không thêm trường ngoài hợp đồng E-11 (ảnh, mô tả, nhãn, khung giờ, tùy chọn) — các trường này thuộc hạng mục khác; dữ liệu giả đặt tĩnh trong code, chưa gọi API (việc nối API thật là hạng mục riêng sau này).
- Trang wiki nên cập nhật: trang công nghệ/FE mô tả cấu trúc `src/lib/*.ts` (thêm mục `customerMenu.ts`), và trang lộ trình/nghiệp vụ phần "Menu khách" (mục 3 `docs/nghiep-vu.md`) nên trỏ tới module này làm nguồn dữ liệu tạm cho F-05…F-12.

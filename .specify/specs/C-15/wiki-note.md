# Ghi chú wiki: C-15 — Nhân bản món

- **Đã làm**: thêm API `POST /menu/items/{id}/duplicate` (Owner) nhân bản món menu chung — sao toàn bộ thuộc tính (giá, giá gốc, mô tả, nhãn, trạm, khung giờ) và các nhóm tùy chọn đang gắn (C-11, giữ thứ tự); tên món mới = tên gốc + `" (bản sao)"`; trạng thái luôn `on_sale`, xếp cuối danh mục. Tên vượt 80 ký tự sau hậu tố → 422. Món không tồn tại/đã xóa → 404. Ghi audit `menu_item.duplicate`. FE: nút "Nhân bản" trên mỗi dòng ở `/admin/menu/items`.
- **File code chính**:
  - BE: `app/be/src/services/menu_items.rs` (`duplicate_name`), `app/be/src/http/handlers/menu_items.rs` (`duplicate`), `app/be/src/routes/web.rs` (route mới).
  - FE: `app/fe/src/lib/menuItems.ts` (`duplicateMenuItem`), `app/fe/src/views/admin/MenuItemListView.vue` (nút + xử lý).
  - Test: `app/be/tests/menu_item_api.rs`, `app/fe/src/__tests__/menu-item-list-view.spec.ts`.
- **Quyết định/quy tắc mới**: hậu tố `" (bản sao)"` cố định, không đánh số dù nhân bản nhiều lần; không sao ảnh (cột ảnh chưa tồn tại ở `menu_items`); chỉ áp dụng cho món menu chung (không áp dụng món riêng chi nhánh).
- **Phát hiện phụ (ngoài phạm vi C-15, nên theo dõi)**: cấu hình CORS (`app/be/src/config/cors.rs`) chỉ cho phép `paths: ["api/*", "auth/*", "broadcasting/auth"]` — thiếu `menu/*`, nên mọi màn `/admin/menu/*` của FE dev (cổng 5173) gọi BE (cổng 8000) qua `fetch` đều bị trình duyệt chặn CORS (không riêng C-15). Gọi API trực tiếp (không qua CORS, ví dụ test tích hợp hoặc `curl`) vẫn hoạt động đúng.
- **Trang wiki nên cập nhật**: trang nghiệp vụ/API về quản lý món ăn (mục 4.2 "Món ăn") — bổ sung mục nhân bản món; trang kiến trúc BE (routes/handlers của làn Menu C) — bổ sung route `duplicate`; có thể mở một ghi chú riêng về lỗ hổng CORS `menu/*` nếu wiki có trang theo dõi nợ kỹ thuật/cấu hình.

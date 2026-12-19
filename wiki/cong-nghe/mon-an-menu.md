---
title: Món ăn menu chung (menu_items)
date: 2026-12-05
tags: [be, menu, c-03]
sources: [.specify/specs/C-03/spec.md, app/be/src/services/menu_items.rs, docs/nghiep-vu.md]
---

# Món ăn menu chung — bảng `menu_items` (C-03)

Nguồn: `.specify/specs/C-03/`, `docs/nghiep-vu.md` mục 4.2, BR-10, BR-14.

- Migration `2026_12_05_000009_create_menu_items_table.rs`: `branch_id` (null = chung), `category_id` (FK), `name`, `name_key` (chữ thường, kiểm trùng ở service, không unique vì xóa mềm), `price`/`compare_price` (bigint unsigned, VNĐ nguyên không âm; giá âm bị DB từ chối), `description`, `labels` (chuỗi cách dấu phẩy: new, best, spicy, veg, special), `station` (kitchen/bar/counter), `status` (on_sale/sold_out/hidden), `time_from`/`time_to` (`HH:MM`), `sort`, `deleted_at`.
- `services/menu_items.rs`: struct `MenuItem`, hằng `STATIONS`/`STATUSES`/`LABELS`, `count_in_category`, `find` (bỏ món đã xóa), `name_taken`, `soft_delete`. Không dùng `#[model]`, theo cách của [[danh-muc-menu]].
- `categories::count_items` đã nối thật: đếm món chưa xóa (mọi trạng thái); xóa danh mục còn món → 409 `category_not_empty`, chỉ còn món xóa mềm hoặc rỗng → 204.
- API món đã có ở C-04/C-05 (tạo/sửa + validate, danh sách/xóa/đổi trạng thái); ghi đè chi nhánh E-01, duyệt món riêng P-01 sẽ thêm cột/bảng sau.
- **Ảnh món (C-08)**: cột `menu_items.image_url` VARCHAR(500) nullable (migration `2026_12_19_000001_alter_menu_items_add_image_url`). BE lưu/trả `image_url` khi tạo, sửa từng phần, nhân bản, danh sách, xem một món, và trong menu hiệu lực/menu khách (`EffectiveItem.image_url`). Quy tắc (`services/menu_items.rs::clean_image`, `IMAGE_MAX = 500`): tùy chọn, cắt khoảng trắng, phải là `http://`/`https://` ≤ 500 ký tự; rỗng/`null` = xóa ảnh; không gửi khi PUT = giữ nguyên; sai → 422 khóa `image_url`. FE: `MenuItemFormDialog.vue` gắn `ImageUploader purpose="item"` (N-23), kiểm tra URL phía client, hiện lỗi dưới ô ảnh; chưa hiện thumbnail ở danh sách món quản trị (ngoài phạm vi C-08). Cập nhật `docs/nghiep-vu.md` mục 4.2. Test BE: `tests/menu_item_api.rs::gan_anh_cho_mon`, `tests/effective_menu.rs::tra_anh_mon_trong_menu_hieu_luc`; FE `menu-item-form.spec.ts`, `menu-item-list-view.spec.ts`.
- **Nhân bản món (C-15)**: `POST /menu/items/{id}/duplicate` (Owner), `services/menu_items.rs::duplicate_name` sao toàn bộ thuộc tính (giá, giá gốc, mô tả, nhãn, trạm, khung giờ) + nhóm tùy chọn đang gắn (`item_option_groups`, giữ thứ tự, xem [[nhom-tuy-chon]]). Tên mới = tên gốc + hậu tố cố định `" (bản sao)"` (không đánh số); tên vượt 80 ký tự sau hậu tố → 422; món không tồn tại/đã xóa → 404; trạng thái luôn `on_sale`, xếp cuối danh mục; nhân bản nay chép cả `image_url` (C-08); chỉ áp dụng món menu chung, không áp dụng món riêng chi nhánh. Audit `menu_item.duplicate`. `handlers/menu_items.rs::duplicate`, FE `app/fe/src/lib/menuItems.ts::duplicateMenuItem` + nút "Nhân bản" ở `/admin/menu/items` (`MenuItemListView.vue`).
- **Lỗ hổng CORS (đã sửa ở PR #120, #122: `cors.rs` mở cả đường dẫn gốc và `/*` cho mọi nhóm route)** (phát hiện phụ khi làm C-15, không riêng C-15): `app/be/src/config/cors.rs` chỉ cho phép `paths = ["api/*", "auth/*", "broadcasting/auth"]`, thiếu `"menu/*"` — mọi gọi fetch từ FE dev (port 5173) tới BE (port 8000) cho các route `/menu/*` (không có tiền tố `/api`) bị trình duyệt chặn CORS; API gọi trực tiếp (curl, test tích hợp) vẫn đúng. Cần thêm `"menu/*"` vào `paths` khi xử lý.
- Test: `tests/menu_items.rs`, `tests/menu_item_api.rs` (C-15), FE `src/__tests__/menu-item-list-view.spec.ts`. Liên quan: [[menu-va-da-chi-nhanh]].

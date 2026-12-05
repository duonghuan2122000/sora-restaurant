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
- Chưa có API món (C-04 tạo/sửa + validate, C-05 danh sách/xóa/đổi trạng thái); ảnh C-08, ghi đè chi nhánh E-01, duyệt món riêng P-01 sẽ thêm cột/bảng sau.
- Test: `tests/menu_items.rs` (5 test). Liên quan: [[menu-va-da-chi-nhanh]].

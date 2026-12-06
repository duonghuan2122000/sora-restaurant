---
title: API nhóm tùy chọn & lựa chọn
date: 2026-12-06
tags: [cong-nghe, menu, c-09]
sources: [.specify/specs/C-09/wiki-note.md, app/be/src/services/option_groups.rs, app/be/src/http/handlers/option_groups.rs, app/be/src/routes/web.rs, app/be/tests/option_groups.rs]
---

# API nhóm tùy chọn & lựa chọn

Hạng mục C-09. Nghiệp vụ: xem [[menu-va-da-chi-nhanh]] mục "Biến thể & tùy chọn thêm". Bảng: xem [[mo-hinh-du-lieu]].

- 2 bảng `option_groups` (tên, `min_select`, `max_select`, `sort`) và `options` (tên, `price_delta`, `sold_out`, `sort`, FK `group_id`), đều xóa mềm bằng `deleted_at`, **không có `branch_id`/tenant** (đúng quyết định "không multi-tenant").
- Quy tắc: tên 1–60 ký tự; `min_select` ≤ `max_select`, cả hai ≥ 0; giá cộng thêm (`price_delta`) ≥ 0.
- API Owner-only: tạo/sửa/xóa nhóm (`/menu/option-groups`), thêm/sửa/sắp xếp/xóa lựa chọn trong nhóm (`/menu/option-groups/{group}/options`). Xóa nhóm kéo theo xóa mềm toàn bộ lựa chọn bên trong. Ghi nhật ký `option_group.*`/`option.*`.
- **Lưu ý routing**: route đăng ký trong `src/routes/web.rs` (nhóm `require_roles(OWNER)`, cạnh `menu/categories`) — **không** dùng `src/routes/api/menu.rs::routes()` (file này hiện rỗng/không dùng), khác với mô tả lý thuyết trong `app/be/AGENTS.md`. Áp dụng cho toàn làn C hiện tại, không riêng C-09.
- Ngoài phạm vi (để hạng mục sau làm):
  - Hết lựa chọn theo chi nhánh — E-07 (`branch_option_overrides`).

## Gắn nhóm vào món (C-11)
- Bảng `item_option_groups` (pivot item–group, có `sort`) + 4 API Owner: liệt kê, gắn, bỏ gắn, sắp lại nhóm của món (`handlers/item_option_groups.rs`).
- Gắn trùng trả 409; bỏ gắn không xóa nhóm; nhóm xóa mềm tự ẩn khỏi món (dòng pivot giữ, lọc lúc đọc); sắp lại cần đủ mọi nhóm đang gắn. Test: `tests/item_option_groups.rs`. C-15 (nhân bản món) sẽ dùng lại.

## Liên quan
[[menu-va-da-chi-nhanh]] · [[mo-hinh-du-lieu]] · [[danh-muc-menu]] · [[mon-an-menu]] · [[lo-trinh-trien-khai]] (Làn C)

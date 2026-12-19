# Ghi chú wiki: C-16 — Áp dụng món mới cho tất cả hoặc một số chi nhánh

- **Đã làm**: `POST /menu/items` nhận thêm trường tùy chọn `branch_ids` (Owner, session + CSRF):
  - vắng/`null` = áp dụng tất cả chi nhánh (mặc định, không ghi gì thêm);
  - mảng id chi nhánh = chỉ các chi nhánh đó bán món; mọi chi nhánh hiện có khác được chèn `branch_item_overrides(branch_id, item_id, enabled = false)`;
  - `[]`, phần tử không phải số, id không tồn tại → 422 `errors.branch_ids`, không tạo món.
  - FE: hộp thoại "Thêm món" có mục "Áp dụng cho chi nhánh" (radio Tất cả / Chỉ một số + checkbox chi nhánh từ `GET /branches`), mặc định tất cả; form "Sửa món" không có mục này; chọn "một số" mà không tích gì bị chặn phía client.
- **File code chính**:
  - BE: `app/be/src/services/menu_items.rs` (`excluded_branches`), `app/be/src/http/handlers/menu_items.rs` (`branch_scope`, `store`), test `app/be/tests/menu_item_branch_scope.rs`.
  - FE: `app/fe/src/lib/menuItems.ts` (`buildMenuItemPayload`/`createMenuItem` nhận `branchIds`), `app/fe/src/components/admin/MenuItemFormDialog.vue`, test `app/fe/src/__tests__/menu-item-form.spec.ts`.
  - Docs: `docs/nghiep-vu.md` (mục 4.7, ghi chú API C-16).
- **Quyết định/quy tắc mới**: tận dụng cơ chế ghi đè E-01 (thiếu dòng = đang bán) thay vì thêm bảng; không đổi response `Item` hay `MenuItemInput`; phạm vi chỉ hỏi khi tạo mới (đổi phạm vi sau đó qua màn Menu tại chi nhánh E-02); nhân bản món vẫn mặc định tất cả chi nhánh.
- **Trang wiki nên cập nhật**: trang nghiệp vụ menu/đa chi nhánh (mục 4.7), trang API quản lý món (C-04/C-16), trang tiến độ lộ trình (C-16 ✅).

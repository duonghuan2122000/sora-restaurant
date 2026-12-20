# Kế hoạch P-04 (chế độ gọn)

- `app/be/src/http/handlers/own_items.rs`: `approve`, `reject` + hàm chung `decide` (khóa dòng món `FOR UPDATE`, chỉ `pending`, cập nhật `menu_items.approval_status` và bản `item_approvals` mới nhất, audit `own_item.approve|reject`, một transaction).
- `app/be/src/routes/web.rs`: `POST /branches/{branch}/own-items/{id}/approve|reject`, nhóm `require_roles(OWNER)` + `require_branch` + `bump_menu_cache` (menu khách có cache).
- `app/be/tests/own_items.rs`: test mới.
- Duyệt gọi lại `merge` để kiểm luật món như lúc gửi duyệt. Không cần migration (P-01 đã có cột).

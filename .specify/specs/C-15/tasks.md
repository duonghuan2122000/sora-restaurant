# Danh sách task: Nhân bản món (C-15)

- [X] T001 BE: thêm `duplicate_name` (ghép `" (bản sao)"` + validate qua `clean_name`) và hàm service `duplicate(id, user_id) -> Result<Item>` trong `app/be/src/services/menu_items.rs` (đọc món gốc menu chung, chèn món mới `status='on_sale'`, `sort` cuối danh mục, sao các dòng `item_option_groups` sang món mới giữ `sort`).
- [X] T002 BE: thêm handler `pub async fn duplicate` trong `app/be/src/http/handlers/menu_items.rs` (Owner, ghi audit `menu_item.duplicate`, trả 201 + món mới; 404 nếu không tìm thấy, 422 nếu tên vượt 80 ký tự).
- [X] T003 BE: thêm route `route.post("/menu/items/{id}/duplicate", menu_items::duplicate);` trong `app/be/src/routes/web.rs` cạnh các route `/menu/items`.
- [X] T004 [P] BE test: thêm test case trong `app/be/tests/menu_items.rs` theo kịch bản plan.md (nhân bản sao đủ thuộc tính + nhóm tùy chọn đúng thứ tự; tên vượt 80 ký tự → 422; món đã xóa → 404; vai trò khác Owner → 403; chưa đăng nhập → 401).
- [X] T005 [P] FE: thêm `duplicateMenuItem(id: number): Promise<MenuItem>` (`POST /menu/items/{id}/duplicate`) trong `app/fe/src/lib/menuItems.ts`.
- [X] T006 FE: thêm nút "Nhân bản" trên mỗi dòng trong `app/fe/src/views/admin/MenuItemListView.vue`, gọi `duplicateMenuItem`, tải lại danh sách và báo "Đã nhân bản món."; lỗi hiện qua `generic(e)` có sẵn.
- [X] T007 [P] FE test: thêm test cho nút "Nhân bản" (gọi đúng API, tải lại danh sách, hiện thông báo) trong `app/fe/src/__tests__/menu-item-list-view.spec.ts`.
- [X] T008: chạy `cargo fmt --check && cargo clippy --all-targets -- -D warnings && cargo test` (trong `app/be`) và `npm run build && npm run test:unit && npm run lint` (trong `app/fe`); lưu log tổng kết vào `.specify/specs/C-15/evidence/` (ví dụ `be-test.log`, `fe-test.log`) kèm ảnh/mô tả bước chạy thử FE theo `quickstart.md`.

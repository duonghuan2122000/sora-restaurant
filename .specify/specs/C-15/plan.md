# Kế hoạch triển khai: Nhân bản món

**Mã PBI**: C-15
**Liên kết spec**: .specify/specs/C-15/spec.md
**Ngày tạo**: 2026-12-07

## Ngữ cảnh kỹ thuật

- BE: Rust, Laravel for Rust 0.1.6 (`app/be`), MySQL. FE: Vue 3 + TypeScript (`app/fe`).
- Phụ thuộc C-11 (đã ✅): bảng `item_option_groups` (item_id, group_id, sort).
- Cột `menu_items` hiện có (xem `create_menu_items_table`, `alter_menu_items_add_approval_status`): `branch_id` (null = menu chung), `category_id`, `name`, `name_key`, `price`, `compare_price`, `description`, `labels`, `station`, `status`, `time_from`, `time_to`, `sort`, `approval_status` (mặc định `approved`). Chưa có cột ảnh — không sao ảnh vì chưa tồn tại trường này ở BE.
- Không có `.specify/memory/constitution.md` trong repo — bỏ qua bước Constitution Check.

## Giai đoạn 0 — Quyết định kỹ thuật

- **Quyết định**: Thêm hàm `duplicate` trong `src/services/menu_items.rs` (đọc món gốc + nhóm tùy chọn gắn, chèn món mới, chèn lại các dòng `item_option_groups`) và handler `POST /menu/items/{id}/duplicate` trong `src/http/handlers/menu_items.rs`, route Owner-only cạnh `/menu/items/{id}` trong `src/routes/web.rs`.
  - **Lý do**: giữ handler mỏng theo quy ước `app/be/AGENTS.md` ("hành động không khớp CRUD → sub-resource handler riêng, không thêm verb tùy ý vào handler CRUD hiện có"); `/duplicate` là sub-resource verb rõ nghĩa, tương tự cách `item_option_groups.rs` là module riêng cho C-11.
  - **Phương án khác**: nhồi logic nhân bản vào `store`/`update` — bị loại vì làm phình handler CRUD và lẫn hai luồng nghiệp vụ khác nhau.
- **Quyết định**: Việc sao `item_option_groups` dùng đúng câu SQL `INSERT INTO item_option_groups (item_id, group_id, sort) SELECT :new_id, group_id, sort FROM item_option_groups WHERE item_id = :old_id` (một câu, giữ nguyên `sort`).
  - **Lý do**: đơn giản, đúng một giao dịch, không cần đọc danh sách nhóm vào Rust rồi lặp insert.
- **Quyết định**: Món mới luôn `status = 'on_sale'`, `sort` = cuối danh mục (dùng lại `rules::next_sort`), không copy `approval_status` khác `approved` (món nguồn thuộc phạm vi là menu chung nên luôn `approved`).
  - **Lý do**: khớp FR-002 và giữ món mới độc lập, không kế thừa trạng thái tạm hết/ẩn của món gốc.
- **Quyết định**: Validate độ dài tên sau khi thêm hậu tố bằng `rules::clean_name` sẵn có (đã chặn > 80 ký tự) — không viết hàm mới.
- **Quyết định FE**: thêm nút "Nhân bản" trên mỗi dòng `MenuItemListView.vue`, gọi `duplicateMenuItem(id)` trong `lib/menuItems.ts` (`POST /menu/items/{id}/duplicate`), tải lại danh sách và báo "Đã nhân bản món." giống mẫu `onSaved`.
  - **Lý do**: tái dùng đúng pattern thông báo + tải lại đã có trong view, không cần hộp thoại riêng vì hành động không cần nhập liệu.

## Giai đoạn 1 — Thiết kế

### Mô hình dữ liệu

Không có bảng mới. `menu_items`: thêm một dòng (các cột như món gốc, tên có hậu tố, `status='on_sale'`, `sort` cuối danh mục). `item_option_groups`: thêm các dòng tương ứng món mới, `group_id`/`sort` sao từ món gốc.

### Hợp đồng API

`POST /menu/items/{id}/duplicate` (Owner, session + CSRF, giống các route `/menu/items/*`)
- 201 → món mới (cùng hình dạng JSON như `GET /menu/items/{id}`, tức `Item` hiện có).
- 404 nếu `id` không tồn tại/đã xóa/không phải menu chung.
- 422 `name` nếu tên sau hậu tố vượt 80 ký tự.
- 401/403 theo middleware Owner-only hiện có của nhóm route.
- Ghi audit `menu_item.duplicate` (`before` = món gốc tóm tắt `{id, name}`, `after` = món mới).

### Kịch bản kiểm thử nhanh

1. Tạo món A có nhóm tùy chọn X, Y (thứ tự X trước Y) → `POST /menu/items/{A}/duplicate` → 201, tên `"A (bản sao)"`, `GET /menu/items/{new}/option-groups` trả đúng [X, Y] theo thứ tự cũ.
2. Món tên dài 77 ký tự → nhân bản → tên 77+9=86 > 80 → 422 lỗi `name`.
3. Món đã xóa mềm → nhân bản → 404.
4. Đăng nhập Manager/Staff/Kitchen → nhân bản → 403; chưa đăng nhập → 401.
5. FE: bấm "Nhân bản" trên một dòng → danh sách có thêm dòng mới tên kèm "(bản sao)", thông báo hiện ra.

## Cấu trúc dự án dự kiến

- `app/be/src/services/menu_items.rs`: thêm `duplicate_name(&str) -> Result<String, &'static str>` (ghép hậu tố + validate qua `clean_name`) và hàm service `duplicate(id, user_id)`.
- `app/be/src/http/handlers/menu_items.rs`: thêm `pub async fn duplicate(...)`.
- `app/be/src/routes/web.rs`: thêm `route.post("/menu/items/{id}/duplicate", menu_items::duplicate);` cạnh các route `/menu/items`.
- `app/be/tests/menu_items.rs` (hoặc file test item hiện có): thêm test case theo kịch bản trên.
- `app/fe/src/lib/menuItems.ts`: thêm `duplicateMenuItem(id: number): Promise<MenuItem>`.
- `app/fe/src/views/admin/MenuItemListView.vue`: thêm nút "Nhân bản" + xử lý gọi/tải lại/thông báo.
- `app/fe/src/__tests__/menu-item-list-view.spec.ts` (hoặc `menu-items.spec.ts`): thêm test cho nút nhân bản.
- Bằng chứng test: `.specify/specs/C-15/evidence/`.

## Rủi ro & ngoại lệ có lý do

- Không copy ảnh món vì cột ảnh chưa tồn tại trong `menu_items` ở BE hiện tại — không phải thiếu sót của C-15, nằm ngoài phạm vi vì hạ tầng ảnh món chưa triển khai.
- C-12 (FE gắn nhóm tùy chọn trong form món) chưa xong — C-15 không phụ thuộc C-12, chỉ cần chứng minh nhóm tùy chọn được sao đúng qua API `GET /menu/items/{id}/option-groups` (đã có từ C-11), không cần UI hiển thị nhóm trong form món.

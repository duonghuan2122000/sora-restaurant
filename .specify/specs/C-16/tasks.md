# Danh sách Task: Áp dụng món mới cho tất cả hoặc một số chi nhánh

**Mã PBI**: C-16
**Nguồn**: plan.md, spec.md

## Pha 1: Setup

- [X] T001 BE: thêm hàm thuần `excluded_branches(all: &[i64], selected: &[i64]) -> Vec<i64>` kèm unit test trong `app/be/src/services/menu_items.rs` (trả các chi nhánh có trong `all` mà không nằm trong `selected`, không trùng).

## Pha 2: User Story 1 - Tạo món theo phạm vi chi nhánh (Ưu tiên: P1)

**Mục tiêu**: Owner tạo món mới qua `POST /menu/items`, mặc định áp dụng tất cả chi nhánh; khi gửi `branch_ids` thì chỉ các chi nhánh đó bán món, các chi nhánh còn lại có ghi đè `enabled = false`.
**Tiêu chí kiểm thử độc lập**: Gọi `POST /menu/items` với/không có `branch_ids`, kiểm `branch_item_overrides` và `effective_menu::for_branch`.

- [X] T002 [US1] BE test: tạo file `app/be/tests/menu_item_branch_scope.rs` với các test tích hợp — không gửi `branch_ids` → không có ghi đè, mọi chi nhánh thấy món; `branch_ids: [A]` khi có A, B → A thấy món, B không thấy và có dòng `enabled=false`; `branch_ids: [A, B]` → không có ghi đè; `branch_ids: []`, `["a"]`, `[999999]` → 422 trường `branch_ids` và không tạo món; Manager → 403; audit `menu_item.create` được ghi.
- [X] T003 [US1] BE: trong `app/be/src/http/handlers/menu_items.rs` thêm hàm `branch_scope(body)` kiểm `branch_ids` tùy chọn (vắng/`null` = tất cả; mảng số nguyên không rỗng, mọi id tồn tại trong `branches`, nếu sai → 422 `branch_ids`) và trong `store` ghi các dòng `branch_item_overrides` với `enabled = 0` cho từng chi nhánh trong `excluded_branches` trước khi ghi audit `menu_item.create`. Không đổi route/response.

## Pha 3: User Story 2 - Form thêm món chọn phạm vi chi nhánh (Ưu tiên: P1)

**Mục tiêu**: Form "Thêm món" có mục "Áp dụng cho chi nhánh" (mặc định tất cả); chọn một số chi nhánh thì gửi `branch_ids`; form "Sửa món" không hiện mục này.
**Tiêu chí kiểm thử độc lập**: Test component `MenuItemFormDialog` kiểm payload gửi `createMenuItem`/`updateMenuItem` và thông báo lỗi.

- [X] T004 [P] [US2] FE: trong `app/fe/src/lib/menuItems.ts` cho `buildMenuItemPayload(input, branchIds?: number[] | null)` và `createMenuItem(input, branchIds?: number[] | null)` gắn `branch_ids` vào body khi `branchIds` là mảng; giữ nguyên payload/hành vi khi không truyền.
- [X] T005 [US2] FE: trong `app/fe/src/components/admin/MenuItemFormDialog.vue`, khi tạo mới (`!item`) tải chi nhánh bằng `fetchBranchList()` (`app/fe/src/lib/branches.ts`) và hiện mục "Áp dụng cho chi nhánh": radio "Tất cả chi nhánh" (mặc định) / "Chỉ một số chi nhánh" + checkbox từng chi nhánh (`name="branch_ids"`); chọn "một số" mà không tích chi nhánh nào → lỗi `branch_ids` ("Chọn ít nhất một chi nhánh.") và không submit; khi lưu truyền `branchIds` cho `createMenuItem`; lỗi tải danh sách chi nhánh hiện gợi ý nhẹ, không chặn mặc định tất cả.
- [X] T006 [P] [US2] FE test: thêm test vào `app/fe/src/__tests__/menu-item-form.spec.ts` — tạo món mặc định không gửi `branch_ids`; chọn "một số chi nhánh" + tích chi nhánh → `createMenuItem` nhận mảng id; không tích → hiện lỗi `branch_ids`, không gọi API; sửa món không hiện mục phạm vi chi nhánh.

## Pha cuối: Polish & Cross-cutting

- [X] T007 Chạy kiểm tra BE (`cargo fmt --check`, `cargo clippy --all-targets -- -D warnings`, `cargo test` trong `app/be`) và FE (`npm run build`, `npm run test:unit`, `npm run lint` trong `app/fe`); ghi kết quả vào `.specify/specs/C-16/evidence/testcases.md` (kèm bước thử giao diện `agent-browser` hoặc lý do không chạy được) và tạo `.specify/specs/C-16/wiki-note.md`.

## Sơ đồ phụ thuộc

- T001 → T002 → T003 (BE tuần tự).
- T004 → T005 → T006 (FE tuần tự; T004 có thể bắt đầu song song sau khi chốt hợp đồng ở plan.md).
- T007 sau khi T001–T006 xong.

## Chiến lược triển khai

- MVP: US1 (BE) + US2 (FE) cùng một PR vì form mới dùng được với API mới.
- Thứ tự: T001 → T002 → T003 → T004 → T005 → T006 → T007.

# Kế hoạch triển khai: Áp dụng món mới cho tất cả hoặc một số chi nhánh

**Mã PBI**: C-16
**Liên kết spec**: .specify/specs/C-16/spec.md
**Ngày tạo**: 2026-12-19

## Ngữ cảnh kỹ thuật

- BE: Rust, Laravel for Rust 0.1.6 (`app/be`), MySQL. FE: Vue 3 + TypeScript (`app/fe`).
- Phụ thuộc C-04 (✅): `POST /menu/items`, `app/be/src/http/handlers/menu_items.rs`; E-01 (✅): bảng `branch_item_overrides (branch_id, item_id, enabled)` và `services/effective_menu.rs` đọc `COALESCE(o.enabled, 1) = 1` (thiếu dòng = đang bán).
- Không có `.specify/memory/constitution.md` — bỏ qua Constitution Check.
- Không cần migration mới: dùng `branch_item_overrides.enabled = 0` cho chi nhánh không được chọn.

## Giai đoạn 0 — Quyết định kỹ thuật

- **Quyết định (hợp đồng API)**: `POST /menu/items` nhận thêm trường tùy chọn `branch_ids`:
  - vắng mặt hoặc `null` → áp dụng tất cả chi nhánh (mặc định, không ghi gì thêm vào `branch_item_overrides` — tương đương hành vi cũ);
  - mảng số nguyên ≥ 1 phần tử → chỉ các chi nhánh đó bán món; với mọi chi nhánh hiện có **không** nằm trong danh sách, chèn `branch_item_overrides(branch_id, item_id, enabled=0)`.
  - `[]`, phần tử không phải số, hoặc id không tồn tại → 422 trường `branch_ids`, không tạo món.
  - **Lý do**: tận dụng đúng cơ chế ghi đè E-01 (thiếu dòng = bán, `enabled=0` = tắt), không thêm cột/bảng; mặc định không gửi gì giữ tương thích test/API hiện có.
  - **Phương án khác**: bảng `item_branches` riêng — bị loại vì trùng chức năng với `branch_item_overrides` và phải sửa `effective_menu`/mọi truy vấn chi nhánh.
- **Quyết định (BE)**: thêm hàm thuần `excluded_branches(all: &[i64], selected: &[i64]) -> Vec<i64>` (có unit test) trong `services/menu_items.rs`; handler `store` kiểm `branch_ids` (hàm `branch_scope`) trước khi chèn món, chèn món, rồi chèn override `enabled = 0` cho các chi nhánh bị loại; route hiện có giữ nguyên (đã Owner-only + `bump_menu_cache`).
  - **Lý do**: giữ handler mỏng, phần lọc thuần dễ test; ghi đè trước khi audit để trạng thái hoàn tất khi ghi log.
  - **Phương án khác**: nhận `all_branches: bool` + `branch_ids` — bị loại vì mặc định vắng mặt đã là tất cả, thêm cờ dư.
- **Quyết định (FE)**: `MenuItemFormDialog.vue` chỉ hiện mục "Áp dụng cho chi nhánh" khi tạo mới: radio "Tất cả chi nhánh" (mặc định) / "Chỉ một số chi nhánh" + checkbox các chi nhánh lấy từ `fetchBranchList()` (`GET /branches`, Owner nhận tất cả). Chọn "một số" mà không tích gì → lỗi `branch_ids` phía client. `createMenuItem(input, branchIds?)` gửi `branch_ids` khi là "một số"; `updateMenuItem` không gửi.
  - **Lý do**: tái dùng `branches.ts` sẵn có và pattern `useFormErrors` của form; không đổi `MenuItemInput`/`MenuItem` để không phá test cũ.
  - **Phương án khác**: thêm màn/hộp thoại chọn chi nhánh riêng sau khi lưu — bị loại vì thêm bước thủ công, trái mục tiêu SC-001.

## Giai đoạn 1 — Thiết kế

### Mô hình dữ liệu

Không có bảng mới. `menu_items`: thêm 1 dòng như hiện có. `branch_item_overrides`: thêm các dòng `(branch_id, item_id, enabled = 0, created_at, updated_at)` cho chi nhánh không được chọn (nếu đã có dòng thì không xảy ra vì món vừa tạo).

### Hợp đồng API

`POST /menu/items` (Owner, session + CSRF) — body như C-04, thêm tùy chọn:
```json
{ "category_id": 1, "name": "Phở bò", "price": 55000, "station": "kitchen", "branch_ids": [1] }
```
- Vắng `branch_ids` / `null` → 201, món bán ở mọi chi nhánh (mặc định).
- `branch_ids: [1]` → 201, chi nhánh 1 bán (không có ghi đè), mọi chi nhánh khác có ghi đè `enabled = false`.
- `branch_ids: []`, `"1"`, `[999]` → 422 `errors.branch_ids`, không tạo món.
- Lỗi quyền (401/403) và các lỗi validate món khác giữ nguyên như C-04.

### Kịch bản kiểm thử nhanh

1. Không truyền `branch_ids` → không có dòng `branch_item_overrides` nào; `effective_menu::for_branch` của mọi chi nhánh có món.
2. Hai chi nhánh A, B; tạo món với `branch_ids: [A]` → menu hiệu lực A có món, B không có; `GET /branches/{B}/item-overrides` có dòng `enabled=false` cho món mới; audit `menu_item.create` có 1 dòng.
3. `branch_ids: [A, B]` (tất cả) → không có dòng ghi đè.
4. `branch_ids: []`, `["a"]`, `[999999]` → 422 trường `branch_ids`, `menu_items` không tăng.
5. Manager gọi `POST /menu/items` kèm `branch_ids` → 403.
6. FE: tạo món mặc định → `createMenuItem` không có `branch_ids`; chọn một số chi nhánh → gửi đúng mảng id; không tích chi nhánh nào → chặn submit, hiện lỗi `branch_ids`; form sửa món không hiện mục phạm vi chi nhánh.

## Cấu trúc dự án dự kiến

- `app/be/src/services/menu_items.rs`: `excluded_branches` + unit test.
- `app/be/src/http/handlers/menu_items.rs`: kiểm `branch_ids` trong `store`, ghi ghi đè chi nhánh bị loại.
- `app/be/tests/menu_item_branch_scope.rs`: test tích hợp (mới).
- `app/fe/src/lib/menuItems.ts`: `buildMenuItemPayload`/`createMenuItem` nhận `branchIds` tùy chọn.
- `app/fe/src/components/admin/MenuItemFormDialog.vue`: mục "Áp dụng cho chi nhánh" khi tạo mới.
- `app/fe/src/__tests__/menu-item-form.spec.ts`: test chọn phạm vi.
- Bằng chứng: `.specify/specs/C-16/evidence/testcases.md`.

## Rủi ro & ngoại lệ có lý do

- Nếu danh sách chi nhánh (`GET /branches`) lỗi, form vẫn để mặc định "Tất cả chi nhánh" và hiện gợi ý thử lại — không chặn lưu mặc định.
- Không đổi `MenuItem` response hay `buildMenuItemPayload` mặc định để tránh phá vỡ test và hợp đồng C-04/C-05 hiện có.

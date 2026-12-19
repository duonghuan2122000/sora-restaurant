# Danh sách Task: Gắn ảnh vào món

**Mã PBI**: C-08
**Nguồn**: plan.md, spec.md

## Pha 1: Setup

- [X] T001 Tạo migration `app/be/database/migrations/2026_12_19_000001_alter_menu_items_add_image_url.rs` thêm cột `image_url` nullable vào `menu_items`

## Pha 2: Foundational (BE — lưu và trả ảnh món)

- [X] T002 [US1] Thêm `clean_image` (rỗng → null, http(s) ≤ 500 ký tự) + test đơn vị tại `app/be/src/services/menu_items.rs`
- [X] T003 [US1] Thêm `image_url` vào `Item`, `merge`, `store`, `update`, `duplicate`, `index`, `list_in_category` tại `app/be/src/http/handlers/menu_items.rs`
- [X] T004 [US1] Thêm `image_url` vào `EffectiveItem` và truy vấn tại `app/be/src/services/effective_menu.rs`
- [X] T005 [P] [US1] Thêm test API ảnh món (tạo, sửa, xóa, giữ nguyên khi không gửi, từ chối URL sai, nhân bản) tại `app/be/tests/menu_item_api.rs` và kiểm `image_url` trong menu khách tại `app/be/tests/effective_menu.rs`

## Pha 3: User Story 1 - Form món gắn ảnh (FE) (Ưu tiên: P1) 🎯 MVP

**Mục tiêu**: Owner chọn/xem/xóa ảnh trong form món và lưu cùng món.
**Tiêu chí kiểm thử độc lập**: test Vitest form gửi `image_url` đúng payload; ô ảnh hiện ảnh cũ khi sửa.

- [X] T006 [US1] Thêm `image_url` vào `MenuItem`, `MenuItemInput`, `emptyMenuItemInput`, `menuItemToInput`, `validateMenuItem`, `buildMenuItemPayload` tại `app/fe/src/lib/menuItems.ts`; cập nhật test literal `MenuItem` ở `app/fe/src/__tests__/menu-item-list-view.spec.ts`
- [X] T007 [US1] Gắn `<ImageUploader purpose="item" ...>` + `FieldError` vào `app/fe/src/components/admin/MenuItemFormDialog.vue`, thêm `image_url` vào `FIELDS`
- [X] T008 [P] [US1] Bổ sung test ảnh (validate, payload, ô ảnh trong form, lưu/xóa ảnh, ảnh cũ khi sửa) tại `app/fe/src/__tests__/menu-item-form.spec.ts`

## Pha cuối: Polish & Cross-cutting

- [X] T009 Cập nhật quy tắc trường Ảnh của mục 4.2 `docs/nghiep-vu.md` (URL http(s) ≤ 500 ký tự, rỗng = xóa, trả trong API & menu khách)
- [X] T010 Chạy `cargo fmt --check`, `cargo clippy --all-targets`, `cargo test` (BE); `npm run build`, `npm run test:unit`, `npm run lint` (FE)
- [X] T011 Ghi bằng chứng `.specify/specs/C-08/evidence/testcases.md` (+ ảnh `evidence/result.png` nếu chụp được UI bằng `agent-browser`) và `.specify/specs/C-08/wiki-note.md`

## Sơ đồ phụ thuộc

```text
T001 → T002 → T003 → T004 → T005
T003 ─────────────→ T006 → T007 → T008
T005, T008 → T009 → T010 → T011
```

## Chiến lược triển khai

- **MVP**: User Story 1 (BE lưu/trả ảnh + FE form gắn ảnh).
- Một US duy nhất, làm tuần tự BE → FE → kiểm thử → bằng chứng.

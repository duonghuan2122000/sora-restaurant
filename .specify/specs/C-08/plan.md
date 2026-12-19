# Kế hoạch triển khai: Gắn ảnh vào món

**Mã PBI**: C-08
**Liên kết spec**: .specify/specs/C-08/spec.md
**Ngày tạo**: 2026-12-19

## Ngữ cảnh kỹ thuật

| Hạng mục | Giá trị |
|---|---|
| Ngôn ngữ / Runtime | Rust (Laravel for Rust 0.1.6) cho BE; Vue 3 + TypeScript cho FE |
| Framework / Thư viện chính | `menu_items` handler + `effective_menu`; `ImageUploader.vue` (N-23), `menuItems.ts` |
| Lưu trữ dữ liệu | MySQL — thêm cột `menu_items.image_url` (migration mới) |
| Kiểm thử | `cargo test` (BE, MySQL thật); Vitest (`menu-item-form.spec.ts`), `npm run build`, `npm run lint` |
| Nền tảng triển khai | Docker (Garage S3 cho ảnh); không đổi hạ tầng |
| Ràng buộc khác | Tiền là số nguyên VNĐ; không đụng `docs/lo-trinh.md`/`wiki/` (`--batch`) |

## Kiểm tra theo hiến pháp dự án

Không có `.specify/memory/constitution.md`; đối chiếu quyết định đã chốt trong `CLAUDE.md`: không thanh toán, không multi-tenant, không cột tenant — kế hoạch chỉ thêm cột `image_url` trên `menu_items` (món chung), không vi phạm.

## Giai đoạn 0 — Nghiên cứu

Không có điểm `NEEDS CLARIFICATION`.

- **Quyết định**: lưu URL công khai do N-23 phát qua `v-model` vào `menu_items.image_url` (giống B-02 lưu logo/ảnh bìa). **Lý do**: `ImageUploader` đã phát `image.url`, thẻ món khách (`MenuItemCard.vue`) đã hiển thị `item.image_url`. **Phương án khác**: lưu `path` — phải ghép URL hiển thị ở FE/BE, thêm phức tạp không cần.
- **Quyết định**: kiểm `image_url` tùy chọn: rỗng/null = xóa; còn lại phải là `http://`/`https://`, ≤ 500 ký tự (cùng mức B-01). **Lý do**: chặn dữ liệu rác/độ dài vượt cột `string`; khớp quy ước sẵn có. **Phương án khác**: không kiểm — dễ lưu chuỗi rác, vượt 255 ký tự gây lỗi DB.

## Giai đoạn 1 — Thiết kế

- **Mô hình dữ liệu**: cột `menu_items.image_url VARCHAR NULL`.
- **Hợp đồng API** (`POST /menu/items`, `GET|PUT /menu/items/{id}`, `GET /menu/items`): thêm trường `image_url` (string|null); `GET /api/customer/sessions/{token}/menu` trả `image_url` trong mỗi món.
- **UI**: `MenuItemFormDialog.vue` thêm `<ImageUploader purpose="item" v-model="form.image_url" :disabled="busy" />` + `FieldError`.

## Cấu trúc dự án dự kiến

```text
app/be/database/migrations/2026_12_19_000001_alter_menu_items_add_image_url.rs   (mới)
app/be/src/services/menu_items.rs            (clean_image + test)
app/be/src/http/handlers/menu_items.rs       (Item, merge, store, update, duplicate, index, list)
app/be/src/services/effective_menu.rs        (EffectiveItem.image_url)
app/be/tests/menu_item_api.rs                (test ảnh món)
app/fe/src/lib/menuItems.ts                  (MenuItem/MenuItemInput, validate, payload)
app/fe/src/components/admin/MenuItemFormDialog.vue (ô ảnh)
app/fe/src/__tests__/menu-item-form.spec.ts  (test ảnh)
docs/nghiep-vu.md                            (mục 4.2 — quy tắc ảnh)
```

## Rủi ro & ngoại lệ có lý do

- `MenuItem` FE thêm trường bắt buộc `image_url` → cập nhật các test literal đang tạo `MenuItem` để `npm run build`/Vitest qua.
- Không chạy `cargo fmt` làm đổi định dạng file ngoài phạm vi; chỉ format các file đã sửa.

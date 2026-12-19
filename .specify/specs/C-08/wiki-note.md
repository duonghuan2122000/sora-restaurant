# Wiki-note — C-08: Gắn ảnh vào món (form + lưu)

## Đã làm gì
- Thêm cột `menu_items.image_url` (VARCHAR 500, nullable) bằng migration `2026_12_19_000001_alter_menu_items_add_image_url`.
- BE: lưu/trả `image_url` cho món (tạo, sửa từng phần, nhân bản, danh sách, xem một món) và trong menu hiệu lực / menu khách.
- FE: form thêm/sửa món dùng `ImageUploader purpose="item"`, kiểm tra URL phía client, gửi `image_url` (rỗng → `null`), hiện lỗi 422 dưới ô ảnh.
- Cập nhật `docs/nghiep-vu.md` mục 4.2 (quy tắc trường Ảnh + API C-08).

## File code chính
- `app/be/database/migrations/2026_12_19_000001_alter_menu_items_add_image_url.rs`
- `app/be/src/services/menu_items.rs` (`IMAGE_MAX`, `clean_image`)
- `app/be/src/http/handlers/menu_items.rs`
- `app/be/src/services/effective_menu.rs`
- `app/be/tests/menu_item_api.rs`, `app/be/tests/effective_menu.rs`
- `app/fe/src/lib/menuItems.ts`
- `app/fe/src/components/admin/MenuItemFormDialog.vue`
- `app/fe/src/__tests__/menu-item-form.spec.ts`, `app/fe/src/__tests__/menu-item-list-view.spec.ts`

## Quyết định / quy tắc mới
- `image_url` là URL công khai do N-21/N-22/N-23 trả về; rỗng/`null` = xóa ảnh; không gửi khi PUT = giữ nguyên; nhân bản chép ảnh.
- Hợp lệ: chuỗi `http://` hoặc `https://` ≤ 500 ký tự (cắt khoảng trắng); sai → 422 ở khóa `image_url`.
- Ảnh món trả về trong `GET /menu/items`, `GET /menu/items/{id}` và `GET /api/customer/sessions/{token}/menu` (`EffectiveItem.image_url`).
- Chưa hiện ảnh ở danh sách món quản trị (ngoài phạm vi C-08); thẻ món khách `MenuItemCard.vue` đã có sẵn chỗ hiển thị `image_url`.

## Trang wiki nên cập nhật
- `wiki/nghiep-vu/menu.md` (hoặc trang mục 4.2 thực đơn): quy tắc ảnh món và trường `image_url`.
- `wiki/cong-nghe/api.md` (hợp đồng API món & menu khách có `image_url`).
- `wiki/lo-trinh/...` / `wiki/log.md`: đánh dấu C-08 hoàn thành (làm ở bước tổng hợp batch).

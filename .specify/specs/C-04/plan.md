# Kế hoạch triển khai: API tạo/sửa món + validate (C-04)

**PBI**: C-04 · **Spec**: [spec.md](spec.md) · **Phạm vi**: BE (Laravel for Rust)

## Bối cảnh kỹ thuật

- Bảng `menu_items` và `services/menu_items.rs` (hằng STATIONS/STATUSES/LABELS, `find`, `name_taken`) đã có từ C-03; không thêm migration.
- Mẫu theo C-01: `http/handlers/categories.rs` (merge body + kiểm, `ApiError`/`InvalidInput` 422, audit) và `services/categories.rs` (quy tắc thuần + test đơn vị). Route Owner-only trong `routes/web.rs` nhóm `require_roles(OWNER)`.

## File thêm/sửa

- `app/be/src/services/menu_items.rs`: thêm quy tắc thuần `clean_name` (1–80), `round_price` (bước `PRICE_STEP = 1000`, nửa lên), `clean_description` (≤ 300, rỗng = None), `clean_labels`, `check_compare` (giá gốc > giá bán), + test đơn vị; hàm `next_sort`, `labels` (join/split bằng dấu phẩy).
- `app/be/src/http/handlers/menu_items.rs` (mới): `show`, `store`, `update`; gộp body vào món hiện có, kiểm, ghi DB, audit `menu_item.create/update`.
- `app/be/src/http/handlers/mod.rs`: khai báo module.
- `app/be/src/routes/web.rs`: `POST /menu/items`, `GET/PUT /menu/items/{id}` trong nhóm Owner.
- `app/be/tests/menu_item_api.rs` (mới): test tích hợp mọi kịch bản chấp nhận.

## Quyết định

- PUT nhận cập nhật từng phần (giống danh mục C-01); kiểm trên dữ liệu đã gộp (kịch bản 10).
- Giá phải là số nguyên JSON (`as_i64`); số thực/chuỗi → 422 trường `price`. Làm tròn xong mới so với giá gốc. Giá gốc rỗng/null = bỏ.
- Trùng tên dùng `menu_items::name_taken` (đã bỏ khoảng trắng, chữ thường); `name_key` lưu `trim().to_lowercase()`.
- Chuyển danh mục khi sửa: kiểm danh mục đích tồn tại + trùng tên ở đích; `sort` đặt cuối danh mục đích.
- Món chung có `branch_id` NULL; API chỉ thao tác món chung.
- Trạng thái mặc định `on_sale`; khung giờ dùng lại `categories::clean_window`.

## Rủi ro

- Làm tròn 1.000 khiến giá lẻ biến thành 0 (vd 400 → 0): chấp nhận theo spec, ghi trong test.
- Race trùng tên không có unique index (đã chốt ở C-03): chấp nhận như C-01.

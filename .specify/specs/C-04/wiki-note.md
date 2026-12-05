# Wiki note C-04 — API tạo/sửa món + validate

**Đã làm**: `POST /menu/items`, `GET|PUT /menu/items/{id}` (chỉ Owner, session + CSRF như danh mục). PUT sửa từng phần, kiểm trên dữ liệu đã gộp. Audit `menu_item.create/update`.

**File chính**
- `app/be/src/services/menu_items.rs`: quy tắc thuần (`clean_name` 1–80, `round_price`, `check_compare`, `clean_description` ≤300, `clean_labels`, `next_sort`).
- `app/be/src/http/handlers/menu_items.rs`: handler show/store/update.
- `app/be/src/routes/web.rs`: route trong nhóm Owner.
- `app/be/tests/menu_item_api.rs`: 9 test tích hợp.

**Quy tắc/quyết định**
- Giá: số nguyên JSON, làm tròn nửa lên tới bội số `PRICE_STEP = 1000` (hằng, chưa cấu hình được); 400 → 0. Số thực/chuỗi → 422.
- Giá gốc làm tròn cùng bước, phải > giá bán; null xóa giá gốc.
- Trùng tên: không phân biệt hoa thường, trong cùng danh mục, bỏ qua món đã xóa; chuyển danh mục kiểm lại trùng, `sort` xuống cuối danh mục đích.
- Trạng thái mặc định `on_sale`; khung giờ dùng `categories::clean_window`.
- Lỗi 422 theo từng trường (`InvalidInput`); món đã xóa → 404.
- Chưa có: ảnh, danh sách/lọc/xóa/đổi trạng thái (C-05), món riêng chi nhánh.

**Trang wiki nên cập nhật**: trang nghiệp vụ menu/món (`wiki/nghiep-vu/`), trang tiến độ lộ trình (C-04 ✅), trang công nghệ BE (API menu).

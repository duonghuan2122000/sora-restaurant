# Wiki-note: C-09 — Nhóm tùy chọn & lựa chọn (option_groups, options)

**Đã làm**: Thêm 2 bảng `option_groups` (nhóm: tên, min_select, max_select, sort) và `options` (lựa chọn: tên, price_delta, sold_out, sort, FK group_id), đều xóa mềm bằng `deleted_at`, không có `branch_id`/tenant. API CRUD đầy đủ cho Owner: tạo/sửa/xóa nhóm, thêm/sửa/sắp xếp/xóa lựa chọn trong nhóm, xóa nhóm kéo theo xóa mềm toàn bộ lựa chọn bên trong.

**File code chính**:
- `app/be/database/migrations/2026_12_06_000001_create_option_groups_table.rs`
- `app/be/database/migrations/2026_12_06_000002_create_options_table.rs`
- `app/be/src/services/option_groups.rs` (rule: tên 1–60 ký tự, min_select ≤ max_select cả hai ≥0, giá cộng thêm ≥0)
- `app/be/src/http/handlers/option_groups.rs` (index/show/store/update/destroy nhóm + option_store/option_update/option_reorder/option_destroy)
- `app/be/src/routes/web.rs` (route `/menu/option-groups...`, nhóm `require_roles(OWNER)`, cạnh `menu/categories`)
- Test: `app/be/tests/option_groups.rs` (5 kịch bản, PASS)

**Quyết định/quy tắc mới**:
- Routes của làn C (menu) vẫn đăng ký trong `src/routes/web.rs`, KHÔNG dùng `src/routes/api/menu.rs::routes()` (file này hiện rỗng) — khác với mô tả lý thuyết trong `app/be/AGENTS.md`/README của làn C; cần lưu ý nếu có trang wiki mô tả routing theo `routes/api/`.
- `option_groups`/`options` không có `branch_id` theo đúng quyết định "không multi-tenant"; hết tùy chọn theo chi nhánh để dành cho E-07 (`branch_option_overrides`, chưa làm).
- Gắn nhóm tùy chọn vào món cụ thể để dành cho C-11 (`item_option_groups`, chưa làm).

**Trang wiki nên cập nhật**: trang nghiệp vụ về menu/tùy chọn (mục 4.3 docs/nghiep-vu.md), trang mô hình dữ liệu (mục 9 docs/nghiep-vu.md — `option_groups`/`options` đã có API), và (nếu có) trang kiến trúc routing của backend để ghi chú thực tế routes nằm ở `web.rs`.

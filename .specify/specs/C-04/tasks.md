# Tasks: API tạo/sửa món + validate (C-04)

- [x] T001 Thêm quy tắc thuần + test đơn vị (clean_name, round_price, clean_description, clean_labels, check_compare, next_sort) vào app/be/src/services/menu_items.rs
- [x] T002 Tạo handler show/store/update món + audit trong app/be/src/http/handlers/menu_items.rs, khai báo ở app/be/src/http/handlers/mod.rs
- [x] T003 Đăng ký route /menu/items (POST, GET/PUT {id}) trong nhóm Owner ở app/be/src/routes/web.rs
- [x] T004 Viết test tích hợp mọi kịch bản chấp nhận (tên, trùng, làm tròn, giá gốc, mô tả, enum, quyền, 404, audit) ở app/be/tests/menu_item_api.rs
- [x] T005 Chạy cargo fmt --check, clippy, cargo test; ghi log vào .specify/specs/C-04/evidence/ (test-output.txt (đã dọn), test-cases.md)
- [x] T006 Cập nhật docs/nghiep-vu.md mục 4.2 (API C-04) và ghi .specify/specs/C-04/wiki-note.md

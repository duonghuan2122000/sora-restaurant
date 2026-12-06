# Ghi chú wiki: C-11

- Đã làm: bảng `item_option_groups` + 4 API Owner gắn/bỏ/sắp/liệt kê nhóm tùy chọn của món.
- Code chính: `app/be/src/http/handlers/item_option_groups.rs`, migration `2026_12_06_000003_...`, route trong `app/be/src/routes/web.rs`.
- Quy tắc: gắn trùng 409; bỏ gắn không xóa nhóm; nhóm xóa mềm tự ẩn khỏi món (dòng pivot giữ lại, lọc lúc đọc); reorder cần đủ mọi nhóm đang gắn.
- Test: `app/be/tests/item_option_groups.rs` (4 test qua); toàn bộ `cargo test` qua (log trong evidence/).
- Môi trường: toolchain 1.99 không có rustfmt/clippy; fmt kiểm bằng rustfmt stable, clippy chưa chạy được, CI sẽ chạy.
- Trang wiki nên cập nhật: nghiệp vụ menu/tùy chọn, mô hình dữ liệu (item_option_groups), lộ trình (tick C-11, mở C-15).

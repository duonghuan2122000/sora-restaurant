# Test case C-01 (kết quả: PASS)

| Test (app/be/tests/categories.rs) | Input | Expected | Actual |
|---|---|---|---|
| owner_them_danh_muc_co_khung_gio | Owner POST "  Bữa sáng " 06:00–10:00; POST "Đồ uống" | 201, tên đã trim, visible, sort 1 rồi 2, list đúng thứ tự | PASS |
| validate_ten_trung_ten_va_khung_gio | trùng tên khác hoa/thường, tên rỗng, 61 ký tự, thiếu tên, chỉ một đầu giờ, 25:00, from=to; 18:00–02:00 | 422; qua nửa đêm 201 | PASS |
| sua_an_hien_va_xoa_khung_gio | PUT ẩn/hiện, đổi tên, xóa khung giờ bằng null, chỉ gửi time_from, id không có | giữ trường khác; 422; 404 | PASS |
| xoa_mem_va_dung_lai_ten | DELETE rồi GET, thêm lại cùng tên | 204, 404, bản ghi còn với deleted_at, 201 | PASS |
| vai_tro_khac_owner_bi_403_chua_dang_nhap_401 | manager/staff/kitchen mọi thao tác; chưa đăng nhập | 403 / 401, không có bản ghi nào | PASS |
| unit: services::categories::tests | tên, giờ, khung giờ, ensure_deletable(2) | 409 `category_not_empty` khi còn món | PASS |

Chạy toàn bộ: `cargo fmt --check`, `cargo clippy --all-targets -- -D warnings`, `cargo test` đều qua (log: T010-result.log, T006-result.log, T003-result.log).
Lưu ý: quy tắc "còn món" kiểm bằng unit test vì chưa có bảng món (C-03 nối `count_items`).

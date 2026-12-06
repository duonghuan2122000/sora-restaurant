# Test case: T011 — Feature test `app/be/tests/option_groups.rs`

File test: `app/be/tests/option_groups.rs` (5 kịch bản `#[laravel::test]`).
Log chạy: `cargo-test-option-groups.log` (lệnh `cargo test --test option_groups`); toàn bộ test suite: `cargo-test-full.log` (`cargo test`).

| Test | Input | Kỳ vọng | Kết quả |
|---|---|---|---|
| `owner_tao_nhom_va_them_lua_chon` | Owner tạo nhóm "Mức đường" (min=1,max=1), thêm 3 lựa chọn "0%"/"50%"/"100%" | 201 cho mỗi lần tạo; `GET /menu/option-groups/{id}` trả đủ 3 lựa chọn đúng thứ tự | PASS |
| `validate_ten_nguong_chon_va_gia` | Tên rỗng; min>max; min âm; body rỗng; giá cộng thêm âm; tên lựa chọn rỗng; lựa chọn hợp lệ | Các trường hợp vi phạm → 422; trường hợp hợp lệ → 201 | PASS |
| `sua_lua_chon_het_hang_va_sap_xep_lai` | `PUT .../options/{id}` `{sold_out: true}`; `POST .../options/reorder` với thứ tự mới | 200, `sold_out=true`; thứ tự trả về đúng mảng ids đã gửi | PASS |
| `xoa_mem_nhom_keo_theo_lua_chon` | `DELETE /menu/option-groups/{id}` khi nhóm có 1 lựa chọn | 204; `GET` sau đó → 404; bản ghi `option_groups` và `options` vẫn còn nhưng có `deleted_at` | PASS |
| `vai_tro_khac_owner_bi_403_chua_dang_nhap_401` | Gọi không đăng nhập; gọi với role manager/staff/kitchen | Chưa đăng nhập → 401; role khác Owner → 403; không có bản ghi nào được tạo | PASS |

Kết quả tổng: `cargo test --test option_groups` → **5 passed; 0 failed**.
Kết quả toàn bộ suite (bao gồm unit test `services::option_groups`): `cargo test` → **tất cả test pass, 0 failed** (xem `cargo-test-full.log`).
Đã chạy: `cargo fmt --check` (qua), `cargo clippy --all-targets -- -D warnings` (qua, không cảnh báo).

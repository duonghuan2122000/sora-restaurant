# Test case C-03 (tests/menu_items.rs) — tất cả PASS

| Test | Input | Expected | Actual |
| --- | --- | --- | --- |
| luu_mon_voi_gia_nguyen_va_mac_dinh | chèn món giá 55000 | giá nguyên, trạm kitchen, trạng thái on_sale | PASS |
| gia_am_bi_tu_choi | chèn giá -1 | lỗi | PASS |
| xoa_mem_an_khoi_truy_van_va_dung_lai_ten | soft_delete | find=None, dòng còn trong DB, tên dùng lại được | PASS |
| xoa_danh_muc_con_mon_bi_409 | DELETE danh mục còn 1 món | 409 `category_not_empty`, danh mục còn | PASS |
| xoa_danh_muc_chi_con_mon_da_xoa_hoac_rong_thanh_cong | DELETE danh mục rỗng / chỉ món đã xóa | 204 | PASS |

Log: menu-items-result.log, full-test-result.log (toàn bộ cargo test), polish-result.log (fmt, clippy -D warnings đều qua).

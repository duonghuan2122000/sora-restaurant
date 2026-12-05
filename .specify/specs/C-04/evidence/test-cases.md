# Test case C-04 (bằng chứng: `test-output.txt`, `cargo test` toàn bộ qua)

Test tích hợp `app/be/tests/menu_item_api.rs` (9) và test đơn vị `services/menu_items.rs` (5).

| Kịch bản spec | Test |
| --- | --- |
| 1, 2 tạo + xem + thứ tự + audit | `tao_mon_va_xem_lai` |
| 3 tên rỗng / >80 / thiếu | `ten_rong_hoac_qua_80_ky_tu_bi_tu_choi` |
| 4 trùng tên (hoa thường, danh mục khác, món đã xóa, chuyển danh mục) | `trung_ten_trong_danh_muc` |
| 5 làm tròn 1.000, giá 0, giá âm/thực/chuỗi/null | `gia_lam_tron_va_kiem_tra_kieu` |
| 6, 10 giá gốc > giá bán, sửa từng phần, xóa giá gốc | `gia_goc_phai_lon_hon_gia_ban` |
| 7 mô tả 300 | `mo_ta_toi_da_300_ky_tu` |
| 8 trạm/trạng thái/nhãn/giờ/danh mục sai | `gia_tri_ngoai_danh_sach_va_danh_muc_sai` |
| sửa từng phần, chuyển danh mục, 404, audit update | `sua_tung_phan_chuyen_danh_muc_va_audit` |
| 9 quyền (401 chưa đăng nhập, 403 manager) | `chi_owner_duoc_dung` |

Không có ảnh chụp: hạng mục chỉ có BE (API JSON), bằng chứng là log test.

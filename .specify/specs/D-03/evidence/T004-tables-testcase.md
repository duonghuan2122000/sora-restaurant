# Test case D-03 (app/be/tests/tables.rs + unit trong services/tables.rs)

| Test | Kiểm |
| --- | --- |
| tao_ban_sinh_token_ngau_nhien_duy_nhat | 201, token ≥ 12 ký tự, khác nhau, bỏ qua token client, danh sách |
| validate_ten_khu_vuc_va_so_ghe | trùng tên (hoa/thường), khác chi nhánh được, tên rỗng/dài, khu vực thiếu/khác chi nhánh, ghế 0/101 |
| sua_giu_token_va_khong_dung_ban_chi_nhanh_khac | sửa giữ token, trùng tên 422, qua chi nhánh khác 404 |
| xoa_ban_va_khu_vuc_con_ban_bi_chan | xóa khu vực còn bàn 409, xóa bàn rồi xóa khu vực 204, nhật ký |
| phan_quyen_vai_tro_va_chi_nhanh | Manager chi nhánh khác 403, Staff/Kitchen 403, chưa đăng nhập 401 |

Kết quả: T004-tables-result.log (5 test tích hợp + 3 unit qua); full-test-result.log (toàn bộ qua, 0 FAILED).

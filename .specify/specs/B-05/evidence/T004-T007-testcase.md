# Test case B-05 (T004–T007): is_open / next_open

Log: `T004-T007-result.log`. File test: `app/be/tests/opening_hours.rs` (12 test) + 2 unit test trong module. Kết quả: **PASS** (14/14), `cargo fmt --check` và `cargo clippy --all-targets -- -D warnings` sạch.

| Test | Input | Expected | Actual |
|---|---|---|---|
| trong_gio_va_bien | T2 08:00–22:00; 10:00, 08:00, 07:59, 21:59, 22:00 | mở, mở, đóng, mở, đóng; next_open 07:59 = T2 08:00 | PASS |
| gio_utc_quy_doi_sang_gio_vn | 01:00 UTC | mở (08:00 VN); trước 1 giây đóng | PASS |
| qua_nua_dem | T5 18:00–02:00; 23:00, 01:00 T6, 02:00 T6 | mở, mở, đóng | PASS |
| nhieu_ca_va_ngay_khong_co_ca | giữa 2 ca; Chủ nhật nghỉ | next 17:00; next T2 08:00 | PASS |
| ngay_nghi | thứ Tư nghỉ; holidays có phần tử lỗi | đóng cả ngày; next bỏ ngày nghỉ | PASS |
| ca_dem_truoc_ngay_nghi_van_chay_het_ca | T6 nghỉ, 01:00 T6 | mở | PASS |
| chua_cau_hinh_mo_ca_ngay_tru_ngay_nghi | opening_hours NULL / không phải object | mở cả ngày, ngày nghỉ đóng, next 00:00 | PASS |
| trang_thai_tam_dong | paused / closed | đóng, next None | PASS |
| khong_co_ca_trong_14_ngay | `{}` | đóng, next None | PASS |
| du_lieu_hong_khong_gay_loi | ca sai/giờ 25:00/open==close | không panic, chỉ ca hợp lệ | PASS |
| status_khi_mo_khong_co_next_open | đang mở | next_open None | PASS |
| nam_nhuan_va_chuyen_nam | 2028-02-29; qua 2027-01-01 | ngày đúng | PASS |

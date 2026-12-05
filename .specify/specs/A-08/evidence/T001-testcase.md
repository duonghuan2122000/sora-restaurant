# Test case A-08 (T001–T004)

File test: `app/be/tests/staff_accounts.rs` + unit test `quy_tac_nhan_vien_bep` trong `users.rs`. Log: `T001-staff-accounts-result.log`, `full-suite-result.log`, `clippy-result.log`.

| Test | Input | Expected | Actual |
|---|---|---|---|
| tao_bep_phai_co_mot_chi_nhanh_va_tram | Owner tạo kitchen 1 chi nhánh + trạm bar | 201, trạm bar | PASS |
| (cùng) | thiếu trạm / trạm lạ / trạm chi nhánh không giao / 2 chi nhánh / trạm cho staff | 422 theo trường | PASS |
| manager_tao_va_sua_tram_bep_trong_pham_vi | Manager A tạo kitchen A | 201 | PASS |
| (cùng) | tạo kitchen B; tạo manager/owner | 403 | PASS |
| (cùng) | đổi trạm trong phạm vi; sửa tên giữ trạm | 200, giữ/đổi đúng | PASS |
| (cùng) | trạm lạ / trạm bếp chi nhánh B / đổi vai trò | 422 / 403 / 403 | PASS |
| doi_vai_tro_va_chi_nhanh_cua_bep_xu_ly_tram | staff→kitchen không trạm; có trạm; đổi chi nhánh không trạm; 2 chi nhánh; kitchen→staff | 422; 200; 422; 422; trạm null | PASS |
| manager_tao_bi_gioi_han (cập nhật) | Manager tạo kitchen kèm trạm; vai trò manager/chi nhánh B | 201 / 403 | PASS |

Kết quả: staff_accounts 11/11 pass; toàn bộ suite pass; fmt, clippy `-D warnings` sạch.

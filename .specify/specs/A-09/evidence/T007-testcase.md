# Test case A-09 (tests/staff_status.rs)

Kết quả chạy: `T007-staff-status-result.log` (6 passed); toàn bộ: `full-suite-result.log`; `clippy-result.log` (-D warnings sạch).

| Test | Input | Expected | Actual |
|---|---|---|---|
| owner_khoa_roi_mo_khoa | Owner deactivate staff (2 lần), activate | 200 `active=false`; đăng nhập staff 422 `invalid_credentials`; phiên cũ `/auth/me` 401; idempotent; mở khóa đăng nhập lại; audit 2 deactivate + 1 activate | PASS |
| dat_lai_mat_khau | Owner đặt `matkhau-moi-1`; mật khẩu `ngan`; thiếu | 200 không lộ mật khẩu; mật khẩu cũ bị từ chối, mới đăng nhập được; 422; audit `user.reset_password` không chứa mật khẩu | PASS |
| dat_lai_mat_khau_tai_khoan_dang_khoa_van_khoa | Khóa rồi đặt lại mật khẩu | 200, `active=false`, vẫn không đăng nhập được | PASS |
| manager_dung_pham_vi | Manager A thao tác staff A / kitchen B / không tồn tại / manager khác / owner / chính mình | OK / 403 / 403 / 403 / 403 / 403 | PASS |
| owner_khong_tu_khoa_va_404 | Owner tự khóa, đặt mật khẩu owner, id không có | 403, 403, 404 | PASS |
| staff_kitchen_va_khach_bi_chan | staff, kitchen, chưa đăng nhập | 403, 403, 401 | PASS |

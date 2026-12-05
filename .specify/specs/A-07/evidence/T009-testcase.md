# Test case T009 — API nhân viên (A-07)

Lệnh: `cargo test --test staff_accounts` (log: `T009-staff-accounts-result.log`). Kết quả: 8/8 PASS.

| Test | Input | Expected | Actual |
|---|---|---|---|
| owner_thay_moi_nguoi_manager_chi_thay_chi_nhanh_minh | Owner / Manager A gọi GET /users; Manager lọc branch B | Owner thấy 4 người; Manager thấy 3 người có A; lọc B → 403; không lộ mật khẩu | PASS |
| loc_va_phan_trang | role, branch, active, q (kể cả `%`), per_page/page | Đúng dòng khớp, total/page đúng | PASS |
| staff_kitchen_va_khach_bi_chan | Staff, Kitchen, chưa đăng nhập | 403 / 403 / 401 | PASS |
| owner_tao_nhan_vien_va_dang_nhap_duoc | POST hợp lệ (email hoa, phone có khoảng trắng, branch trùng) | 201, chuẩn hóa, đăng nhập bằng phone được, 1 dòng nhật ký | PASS |
| tao_du_lieu_sai_bi_422 | thiếu tên, không liên hệ, mật khẩu ngắn, role lạ/owner, branches rỗng/không tồn tại, email trùng | 422 kèm lỗi đúng trường | PASS |
| manager_tao_bi_gioi_han | Manager A tạo staff/kitchen A; tạo manager; giao B hoặc A+B | 201/201/403/403/403 | PASS |
| owner_sua_nhan_vien | PATCH tên; đổi role+branches; trùng email; bỏ hết liên hệ; role owner; branches rỗng; gửi active/password; id lạ; owner | Giữ nguyên trường không gửi và `station`; 422 các ca sai; active không đổi; 404; 403 | PASS |
| manager_sua_dung_pham_vi | Manager sửa người ngoài phạm vi / không tồn tại / owner / đổi role / chi nhánh ngoài; sửa hợp lệ | 403 các ca sai; hợp lệ giữ chi nhánh ngoài phạm vi (sora-b, sora-c); gửi cùng role OK | PASS |

Toàn bộ bộ test: `full-suite-result.log` (19 nhóm ok, 0 fail); `cargo clippy --all-targets -- -D warnings` sạch (`clippy-result.log`); `cargo fmt --check` qua.

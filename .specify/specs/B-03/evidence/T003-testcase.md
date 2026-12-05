# Test case B-03 (tests/branches.rs + unit test services/branches.rs)

Kết quả: PASS toàn bộ (7 test tích hợp + 2 unit test; toàn bộ suite xanh, log: `full-suite-result.log`). fmt và clippy `-D warnings` qua.

| Test | Input | Expected | Actual |
|---|---|---|---|
| owner_tao_chi_nhanh_voi_mac_dinh_va_ghi_nhat_ky | Owner POST /branches hợp lệ | 201, trim tên, chuẩn hóa SĐT, active, auto_confirm=false, ordering_enabled=true, 1 dòng audit `branch.create` | PASS |
| ma_trung_hoac_sai_dang_bi_422 | mã trùng, `Sora Q1`, `sora/q1`, `ab`, `-sora`, `quận-1`, rỗng | 422 lỗi tại `code`, không thêm dòng | PASS |
| du_lieu_sai_khac_bi_422_theo_truong | tên rỗng/>100, SĐT `12`, địa chỉ >255 | 422 theo trường | PASS |
| owner_sua_va_doi_ma_nhung_khong_trung_ma_nguoi_khac | PUT giữ mã, đổi sang mã chi nhánh khác, mã mới + xóa SĐT, id không tồn tại | 200 / 422 / 200 (phone null) / 404; 2 dòng audit `branch.update` | PASS |
| vai_tro_khac_owner_khong_tao_sua_duoc | manager/staff/kitchen POST+PUT; khách POST | 403; khách 401; dữ liệu không đổi | PASS |
| owner_thay_tat_ca_manager_chi_thay_chi_nhanh_duoc_giao | Owner và Manager GET danh sách/chi tiết | Owner 2, Manager 1; Manager xem chi nhánh khác 403; Owner id lạ 404 | PASS |
| staff_kitchen_khach_khong_xem_duoc_danh_sach | GET /branches | 403 / 403 / 401 | PASS |

# Test case D-01 — API khu vực (`app/be/tests/areas.rs`) và quy tắc (`services/areas.rs`)

Môi trường: MariaDB 10.11 cục bộ, `cargo test --test areas`. Log: `T004-areas-result.log`, `T003-unit-result.log`, toàn bộ: `full-test-result.log`. Kết quả chung: PASS (7/7 tích hợp, 4/4 đơn vị, toàn bộ bộ test BE qua; fmt và clippy `-D warnings` sạch).

| # | Test | Input | Expected | Actual | Kết quả |
| --- | --- | --- | --- | --- | --- |
| 1 | manager_them_xem_khu_vuc_theo_thu_tu | Manager A POST "  Tầng 1 ", "Sân vườn"; GET | 201, tên đã trim, sort 1 rồi 2; danh sách theo thứ tự thêm | đúng | PASS |
| 2 | validate_ten_va_trung_ten_trong_chi_nhanh | tên "tầng 1" trùng, rỗng, 61 ký tự; cùng tên ở chi nhánh B | 422 x3; chi nhánh B 201 | đúng | PASS |
| 3 | doi_ten_va_khong_dung_khu_vuc_chi_nhanh_khac | PUT đổi tên; đổi sang tên đã có; giữ tên; gọi qua chi nhánh khác | 200; 422; 200; 404 | đúng | PASS |
| 4 | sap_xep_lai_thu_tu | reorder đủ id; thiếu; lặp; id lạ; không phải mảng; id của chi nhánh khác | 200 đúng thứ tự mới; các trường hợp sai 422 và thứ tự giữ nguyên | đúng | PASS |
| 5 | xoa_khu_vuc_va_ghi_nhat_ky | DELETE 2 lần | 204 rồi 404; audit `area.create`, `area.delete` có branch_id | đúng | PASS |
| 6 | quyen_chi_nhanh_va_vai_tro | Manager A gọi chi nhánh B; Owner chi nhánh 999999 | 403; 404; Owner chi nhánh có thật 200 | đúng | PASS |
| 7 | staff_kitchen_va_khach_bi_tu_choi | staff, kitchen, chưa đăng nhập | 403, 403, 401 | đúng | PASS |
| 8 | đơn vị: ensure_deletable | 0 bàn / 2 bàn | Ok / 409 `area_not_empty` | đúng | PASS |

Ghi chú: quy tắc "còn bàn không xóa" mới kiểm ở mức đơn vị, vì bảng bàn thuộc D-03 (`count_tables` tạm trả 0).

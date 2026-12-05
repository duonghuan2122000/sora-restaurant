# Test case B-06 (kết quả: PASS)

| Task | Input | Expected | Actual |
|---|---|---|---|
| T001 | ca 17-22 và 08-12 thứ Hai; ca trùng giờ, chồng, giờ 25:00, thứ lạ; ngày nghỉ 2026-02-30 | chuẩn hóa đủ 7 khóa, sắp theo giờ; lỗi cho dữ liệu sai | PASS (unit test `services::branch_hours`) |
| T002 | Owner PUT/GET hours; PUT dữ liệu sai; Manager/Staff/khách | lưu + nhật ký `branch.hours.update`; 422; 403/401; 404 | PASS (`cargo test --test branch_hours`, 3 test) |
| T006 | Hộp thoại Owner/Manager, thêm ngày nghỉ, lỗi client/422 | Owner lưu được, Manager chỉ xem, lỗi hiện dưới ngày | PASS (6 test vitest) |

Log: `be-test-result.log`, `fe-test-result.log`, `fe-build-result.log`, `fe-lint-result.log`.
Không chụp ảnh giao diện: môi trường không có trình duyệt chạy app cùng backend.

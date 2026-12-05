# Test case A-10 (T007–T008): Màn danh sách nhân viên

Chạy `npx vitest run` trong `app/fe`: 20 file, 139 test PASS (mới: `staff.spec.ts`, `staff-view.spec.ts`). `npm run build` và `npm run lint` PASS. Log: `T009-result.log`. Không chụp ảnh màn hình (môi trường không có trình duyệt dùng được).

| # | Input | Expected | Actual |
|---|-------|----------|--------|
| 1 | Mở màn, API trả 2 nhân viên | Hiện vai trò, chi nhánh (kèm trạm), liên hệ, trạng thái, tổng | PASS |
| 2 | Chọn vai trò / chi nhánh / trạng thái | Gọi lại với đúng bộ lọc, trang 1 | PASS |
| 3 | Gõ nhanh "l","la","lan" | Chỉ 1 lần gọi sau 300 ms | PASS |
| 4 | 45 bản ghi | "Trang 1 / 3", Trước khóa, Sau sang trang 2, đổi lọc về trang 1 | PASS |
| 5 | Không kết quả | Báo rỗng, Xóa bộ lọc tải lại | PASS |
| 6 | Lỗi mạng khi tải | Báo lỗi, Thử lại hiện danh sách | PASS |
| 7 | Lỗi tải chi nhánh | Danh sách vẫn hiện | PASS |
| 8 | Yêu cầu cũ về sau yêu cầu mới | Giữ kết quả mới | PASS |
| 9 | owner/manager mở `/admin/staff` | Vào được | PASS |
| 10 | staff/kitchen mở `/admin/staff` | Chuyển về `/admin` | PASS |
| 11 | `buildStaffQuery`, `fetchStaff`, `fetchBranches` | Đúng chuỗi truy vấn và đường dẫn | PASS |

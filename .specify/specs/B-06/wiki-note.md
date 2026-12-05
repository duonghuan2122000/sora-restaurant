# Ghi chú wiki B-06

**Đã làm**: API `GET/PUT /branches/{id}/hours` (giờ mở cửa theo thứ + ngày nghỉ) và hộp thoại "Giờ mở cửa" ở `/admin/branches`.

**File chính**
- BE: `app/be/src/services/branch_hours.rs`, `src/http/handlers/branch_hours.rs`, `src/routes/web.rs`, `tests/branch_hours.rs`
- FE: `app/fe/src/lib/branchHours.ts`, `components/admin/BranchHoursDialog.vue`, `views/admin/BranchListView.vue`

**Quy tắc mới**
- Chỉ Owner sửa; Manager xem chi nhánh được giao. Ghi nhật ký `branch.hours.update`.
- `opening_hours` null = mở cả ngày; object luôn đủ 7 khóa; tối đa 4 ca/ngày, ca cùng ngày không chồng nhau; `close < open` = qua nửa đêm; `open == close` bị từ chối.
- `holidays`: `YYYY-MM-DD`, bỏ trùng, sắp xếp, tối đa 400.
- Lỗi 422 dùng khóa phẳng `opening_hours.mon`, `holidays`. GET trả thêm `open`, `next_open`.

**Trang wiki nên cập nhật**: nghiệp vụ chi nhánh (4.6), BR-07, màn quản trị chi nhánh, lộ trình (đánh dấu B-06 xong, tick checklist).

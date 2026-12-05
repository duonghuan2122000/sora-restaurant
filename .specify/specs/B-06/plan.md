# Kế hoạch: B-06 Giờ mở cửa theo thứ + ngày nghỉ

**Nguồn**: spec.md

## Backend (`app/be`)
- `src/services/branch_hours.rs` (mới): `clean_opening_hours`, `clean_holidays` thuần, có unit test; dùng `parse_hm`/`parse_date` (đổi thành `pub` ở `services/opening_hours.rs`).
- `src/http/handlers/branch_hours.rs` (mới): `show`, `update`; `show` tính `open`/`next_open` bằng `opening_hours::status` với giờ hiện tại.
- `src/routes/web.rs`: `GET .../hours` (MANAGEMENT + `require_branch`), `PUT .../hours` (OWNER + `require_branch`).
- `tests/branch_hours.rs` (mới): lưu/đọc/nhật ký, 422, phân quyền.
- Không có migration.

## Frontend (`app/fe`)
- `src/lib/branchHours.ts`: kiểu, `validateHours`, `buildHoursPayload`, `fetchBranchHours`, `saveBranchHours`.
- `src/components/admin/BranchHoursDialog.vue`; nút "Giờ mở cửa" trong `views/admin/BranchListView.vue`.
- `src/__tests__/branch-hours.spec.ts`.

## Rủi ro
- BR-07, hợp đồng B-05 (ca thuộc ngày bắt đầu): form không được tạo dữ liệu khác hợp đồng; luôn gửi đủ 7 khóa.
- Mã lỗi 422 dùng khóa phẳng chứa dấu chấm, test đọc qua object `errors`.

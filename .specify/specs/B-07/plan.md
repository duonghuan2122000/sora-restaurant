# Kế hoạch triển khai: B-07 — Cấu hình vận hành chi nhánh

## File sẽ thêm/sửa

**BE**
- `app/be/database/migrations/2026_12_06_000023_alter_branches_add_kitchen_alert_minutes.rs` (mới): thêm cột `kitchen_alert_minutes` INT, default 15.
- `app/be/src/services/branches.rs`: thêm `clean_kitchen_alert_minutes` (1–240).
- `app/be/src/http/handlers/branches.rs`: `Branch` struct thêm `kitchen_alert_minutes`; `find`/`index`/`from_row` cập nhật câu SELECT.
- `app/be/src/http/handlers/branch_settings.rs` (mới): `show` (GET), `update` (PUT) cho `ordering_enabled`, `auto_confirm`, `kitchen_alert_minutes`; ghi nhật ký `branch.settings.update`.
- `app/be/src/http/handlers/mod.rs` (hoặc nơi khai báo module): khai báo `branch_settings`.
- `app/be/src/routes/web.rs`: `PUT /branches/{branch}/settings` (Owner, `require_branch`); `GET /branches/{branch}/settings` (Owner+Manager, `require_branch`).
- `app/be/tests/branch_settings.rs` (mới): quyền (Owner sửa được, Manager/Staff/Kitchen 403, chưa đăng nhập 401), validate ngưỡng (0, âm, >240, không phải số → 422 theo field), lưu đúng giá trị, audit log.
- `app/be/database/schema/` : không cần squash tay (schema dump tự tạo lúc migrate nếu quy ước dự án yêu cầu) — kiểm tra quy ước trước khi đụng.

**FE**
- `app/fe/src/lib/branches.ts`: `Branch` thêm `kitchen_alert_minutes: number`; thêm `BranchSettings` type, `fetchBranchSettings`, `saveBranchSettings`, `validateBranchSettings`.
- `app/fe/src/components/admin/BranchSettingsDialog.vue` (mới): 2 checkbox (cho tự gọi món, tự xác nhận) + input số (ngưỡng cảnh báo bếp), disabled khi không phải Owner; theo pattern `BranchHoursDialog.vue`.
- `app/fe/src/views/admin/BranchListView.vue`: thêm nút "Vận hành" mở `BranchSettingsDialog`.
- `app/fe/src/__tests__/branch-settings.spec.ts` (mới): hiển thị giá trị, submit, lỗi 422, Manager chỉ đọc.

## Quyết định kỹ thuật chính

- Tách endpoint riêng `/branches/{id}/settings` (không gộp vào `PUT /branches/{id}` hiện có) để không đổi hợp đồng B-03 đang chạy và giữ quyền Manager-xem riêng biệt như B-06 (hours).
- `ordering_enabled`, `auto_confirm` đã có cột DB từ B-03 — chỉ bổ sung API cập nhật, không migration cho hai cột này.
- `kitchen_alert_minutes`: cột mới, default 15, NOT NULL, ràng buộc 1–240 kiểm ở service layer (không CHECK constraint DB, theo mẫu `clean_*` của `services/branches.rs`).
- PUT yêu cầu đủ 3 trường (tránh hiểu sai client cũ thiếu trường — theo spec FR, trường hợp biên).

## Điểm rủi ro / BR liên quan

- BR liên quan: mục 4.3 (bếp, ngưỡng cảnh báo thẻ đơn), 4.6 (chi nhánh — dòng "Cấu hình theo chi nhánh"), quyết định đã chốt "Mặc định nhân viên xác nhận đơn trước khi xuống bếp (`auto_confirm = false`)" trong CLAUDE.md gốc — không đổi mặc định.
- Rủi ro: nhầm quyền sửa (Manager không được sửa, chỉ Owner) — test phải phủ đủ 4 vai trò + chưa đăng nhập.
- Không đổi hành vi gọi món/xác nhận đơn thực tế (ngoài phạm vi), chỉ lưu cấu hình — tránh lan phạm vi sang làn F/H/K.

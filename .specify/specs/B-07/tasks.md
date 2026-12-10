# Tasks: B-07 — Cấu hình vận hành chi nhánh

- [x] T001 Thêm migration `app/be/database/migrations/2026_12_06_000023_alter_branches_add_kitchen_alert_minutes.rs` (cột `kitchen_alert_minutes` INT NOT NULL default 15).
- [x] T002 Thêm `clean_kitchen_alert_minutes` vào `app/be/src/services/branches.rs` (1–240, số nguyên) kèm unit test.
- [x] T003 Tạo `app/be/src/http/handlers/branch_settings.rs`: `show` (GET, Owner+Manager) và `update` (PUT, Owner) cho `ordering_enabled`, `auto_confirm`, `kitchen_alert_minutes`; ghi nhật ký `branch.settings.update`.
- [x] T004 Khai báo module trong `app/be/src/http/handlers/mod.rs` (`pub mod branch_settings;`) và nối route trong `app/be/src/routes/web.rs` (`GET`/`PUT /branches/{branch}/settings`, đúng middleware vai trò + `require_branch`).
- [x] T005 Cập nhật `app/be/src/http/handlers/branches.rs` (`Branch` struct, `from_row`, `find`, `index`) thêm trường `kitchen_alert_minutes` vào các câu SELECT hiện có.
- [x] T006 [P] Viết `app/be/tests/branch_settings.rs`: Owner xem/sửa được; Manager chỉ xem (403 khi sửa); Staff/Kitchen 403; chưa đăng nhập 401; ngưỡng 0/âm/>240/không phải số → 422 theo field `kitchen_alert_minutes`; thiếu trường → 422; lưu đúng giá trị và audit log trước/sau.
- [x] T007 Chạy `cargo fmt --check && cargo clippy --all-targets -- -D warnings && cargo test` trong `app/be`, ghi log tóm tắt vào `.specify/specs/B-07/evidence/be-test.log` (đã dọn).
- [x] T008 Cập nhật `app/fe/src/lib/branches.ts`: `Branch.kitchen_alert_minutes`, type `BranchSettings`, `fetchBranchSettings`, `saveBranchSettings`, `validateBranchSettings` (khớp luật 1–240).
- [x] T009 Tạo `app/fe/src/components/admin/BranchSettingsDialog.vue` (theo mẫu `BranchHoursDialog.vue`): 2 checkbox + 1 input số, `can-edit` ẩn nút lưu/disable input cho Manager, hiện lỗi 422 dưới đúng ô.
- [x] T010 [P] Sửa `app/fe/src/views/admin/BranchListView.vue`: thêm nút "Vận hành" mở `BranchSettingsDialog`, nối `@saved`.
- [x] T011 [P] Viết `app/fe/src/__tests__/branch-settings.spec.ts`: hiển thị giá trị hiện tại, submit thành công, lỗi 422 hiện đúng ô, Manager không thấy nút lưu.
- [x] T012 Chạy `npm run build && npm run test:unit && npm run lint` trong `app/fe`, chụp ảnh/console kết quả test và lưu vào `.specify/specs/B-07/evidence/` (log tổng kết + ảnh nếu dùng UI thủ công).

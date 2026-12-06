# Ghi chú wiki — B-07: Cấu hình vận hành chi nhánh

- Đã làm: thêm cột `branches.kitchen_alert_minutes` (mặc định 15, 1–240 phút); endpoint mới
  `GET`/`PUT /branches/{id}/settings` (Owner sửa, Manager chỉ xem chi nhánh được giao) quản lý
  3 cấu hình `ordering_enabled`, `auto_confirm`, `kitchen_alert_minutes`; màn `/admin/branches`
  có nút "Vận hành" mở hộp thoại tương ứng.
- File code chính:
  - BE: `app/be/database/migrations/2026_12_06_000023_alter_branches_add_kitchen_alert_minutes.rs`,
    `app/be/src/services/branches.rs` (`clean_kitchen_alert_minutes`),
    `app/be/src/http/handlers/branch_settings.rs` (mới), `app/be/src/http/handlers/branches.rs`
    (thêm field vào SELECT), `app/be/src/routes/web.rs` (route mới), test
    `app/be/tests/branch_settings.rs`.
  - FE: `app/fe/src/lib/branches.ts` (`BranchSettings`, `fetchBranchSettings`,
    `saveBranchSettings`, `validateBranchSettings`), `app/fe/src/components/admin/BranchSettingsDialog.vue`
    (mới), `app/fe/src/views/admin/BranchListView.vue` (nút "Vận hành"), test
    `app/fe/src/__tests__/branch-settings.spec.ts`.
- Quyết định/quy tắc mới: tách endpoint `/settings` riêng khỏi `PUT /branches/{id}` (không đổi
  hợp đồng B-03); PUT yêu cầu đủ cả 3 trường (thiếu trường nào → 422, tránh hiểu sai trạng thái
  hiện có); quyền sửa chỉ Owner, Manager chỉ xem — nhất quán với B-06 (giờ mở cửa).
- Ngoài phạm vi (để hạng mục sau làm): chặn gọi món thật khi `ordering_enabled=false` (làn F/H),
  bỏ bước xác nhận khi `auto_confirm=true` (làn H/S), dùng `kitchen_alert_minutes` đổi màu thẻ
  đơn trên màn bếp (K-05, đã phụ thuộc B-07 trong lộ trình).
- Trang wiki nên cập nhật: `wiki/nghiep-vu/chi-nhanh.md` (hoặc trang tương đương về B-03/B-04/B-06)
  — thêm mục cấu hình vận hành B-07; `wiki/cong-nghe/...` phần schema `branches` nếu có liệt kê cột;
  trang lộ trình/tiến độ liên quan B-07, K-05.

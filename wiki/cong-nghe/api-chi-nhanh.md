---
title: API chi nhánh
date: 2026-12-06
tags: [cong-nghe, chi-nhanh, b-03, b-07, b-08]
sources: [.specify/specs/B-03/spec.md, .specify/specs/B-03/plan.md, .specify/specs/B-03/evidence/T003-testcase.md, app/be/src/http/handlers/branches.rs, app/be/src/services/branches.rs, app/be/src/routes/web.rs, app/be/tests/branches.rs, .specify/specs/B-07/wiki-note.md, app/be/src/http/handlers/branch_settings.rs, .specify/specs/B-08/wiki-note.md]
---

# API chi nhánh

Hạng mục B-03. Dữ liệu ở bảng `branches` (xem [[mo-hinh-du-lieu]]). Phân quyền theo [[kiem-vai-tro]] và kiểm chi nhánh được giao (A-05).

| Route | Ai | Hành vi |
|---|---|---|
| `GET /branches` | Owner, Manager | Owner thấy tất cả; Manager chỉ chi nhánh được giao; sắp theo tên |
| `GET /branches/{branch}` | Owner, Manager (`require_branch`) | Manager chi nhánh khác 403; Owner id lạ 404 |
| `POST /branches` | chỉ Owner | tạo, 201; mặc định active, `auto_confirm=false`, `ordering_enabled=true` |
| `PUT /branches/{branch}` | chỉ Owner | thay `code, name, address, phone`; 404 nếu không có |

- Mã: 3–50 ký tự, `a-z 0-9 -`, không bắt đầu/kết thúc `-`, không `--`; duy nhất (kiểm trước khi ghi, unique index làm lưới cuối). Tên bắt buộc ≤ 100; địa chỉ ≤ 255; SĐT 8–15 chữ số, `+` đầu tùy chọn, lưu dạng chuẩn hóa; rỗng = NULL. Sai → 422 theo trường.
- Ghi nhật ký `branch.create` / `branch.update` (before/after).
- Quyết định tự chọn: Manager chỉ xem, không sửa; cho đổi mã; không phân trang.
- Ngoài phạm vi: giờ mở cửa (B-05/B-06), tạm đóng (B-08), màn FE (B-04).

## Cấu hình vận hành chi nhánh (B-07)

- `GET`/`PUT /branches/{id}/settings` — tách riêng khỏi `PUT /branches/{branch}` để không đổi hợp đồng B-03. Owner sửa, Manager (chi nhánh được giao) chỉ xem; `PUT` yêu cầu đủ cả 3 trường (thiếu trường nào → 422, tránh hiểu sai trạng thái hiện có).
- 3 cấu hình: `ordering_enabled`, `auto_confirm` (đã có từ `branches`, mặc định `false` theo quyết định đã chốt), `kitchen_alert_minutes` (cột mới, mặc định 15, hợp lệ 1–240 phút).
- Ghi nhật ký `branch.settings.update`. Màn FE: nút "Vận hành" trên `/admin/branches` mở `BranchSettingsDialog.vue`.
- Ngoài phạm vi (để hạng mục sau dùng các cờ này): chặn gọi món thật khi `ordering_enabled=false` (làn F/H), bỏ bước xác nhận khi `auto_confirm=true` (làn H/S). Đổi màu thẻ KDS theo `kitchen_alert_minutes` đã làm ở K-05 — thêm endpoint đọc riêng `GET /branches/{branch}/kitchen/settings` trả `{ kitchen_alert_minutes }` cho nhóm quyền KITCHEN (Owner/Manager/Kitchen đúng chi nhánh), không nới quyền cấu hình của B-07; xem [[xu-ly-don-va-kds]].

## Tạm đóng / mở lại chi nhánh (B-08)

- `POST /branches/{branch}/pause` và `POST /branches/{branch}/reopen` — chỉ Owner, dùng lại cột `branches.status` (`active`/`paused`/`closed`, có từ N-08), không thêm migration.
- `pause` chỉ hợp lệ khi chi nhánh đang `active`; chặn 409 nếu còn `table_sessions` nào `status = 'open'` (BR-16). `reopen` chỉ hợp lệ khi đang `paused`. Chi nhánh `closed` (đóng vĩnh viễn) nằm ngoài phạm vi 2 API này.
- Ghi nhật ký `branch.pause` / `branch.reopen`. Chi nhánh `paused` tự động chặn khách quét QR mới (logic đã có từ F-02, không cần sửa).
- FE (B-09, ✅): nút Tạm đóng (có `window.confirm`) / Mở lại chỉ cho Owner trong `BranchListView.vue`, lỗi 409 hiện thông báo BE; chi nhánh `closed` không có nút. `ScanView` hiện "Quán đang tạm nghỉ" khi `branch_unavailable`. Nhãn `paused` = "Tạm đóng" (sửa nhãn cũ).

## Màn quản lý chi nhánh (B-04, FE)

- Route `/admin/branches` (`views/admin/BranchListView.vue`, `meta.managementOnly`): Owner và Manager xem danh sách (không phân trang/lọc, sắp theo tên); chỉ Owner thêm/sửa qua `components/admin/BranchFormDialog.vue` (hộp thoại, lỗi 422 hiện dưới đúng ô, chống bấm đúp).
- Logic `lib/branches.ts` (API, validate khớp B-03, ô trống gửi `null`); mục "Chi nhánh" ở `lib/admin-nav.ts` không còn mờ.

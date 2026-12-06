---
title: API khu vực chi nhánh
date: 2026-12-06
tags: [cong-nghe, khu-vuc, d-01, d-02]
sources: [.specify/specs/D-01/spec.md, .specify/specs/D-01/plan.md, .specify/specs/D-01/evidence/T004-areas-testcase.md, app/be/src/http/handlers/areas.rs, app/be/src/services/areas.rs, app/be/database/migrations/2026_12_05_000010_create_areas_table.rs, app/be/tests/areas.rs, .specify/specs/D-02/wiki-note.md]
---

# API khu vực chi nhánh

Hạng mục D-01. Bảng `areas` (id, branch_id, name, name_key, sort; xem [[mo-hinh-du-lieu]], [[ban-va-qr]]). Route nhóm web, `require_roles(MANAGEMENT)` ([[kiem-vai-tro]]) + `require_branch` ([[kiem-chi-nhanh]]): Owner mọi chi nhánh, Manager chỉ chi nhánh được giao (403), Staff/Kitchen 403, chưa đăng nhập 401.

| Route | Hành vi |
|---|---|
| `GET /branches/{branch}/areas` | danh sách theo `sort, id` |
| `POST /branches/{branch}/areas` | `{name}`, 201, `sort` = cuối danh sách |
| `PUT /branches/{branch}/areas/{id}` | đổi tên; khu vực chi nhánh khác 404 |
| `POST /branches/{branch}/areas/reorder` | `{ids:[...]}` phải đúng toàn bộ khu vực, không lặp; ghi `sort` 1..n |
| `DELETE /branches/{branch}/areas/{id}` | xóa cứng, 204; còn bàn 409 `area_not_empty` |

- Tên 1–60 ký tự sau trim; trùng không phân biệt hoa/thường trong chi nhánh → 422 (unique `(branch_id, name_key)` chặn cả race).
- Ghi nhật ký `area.create|update|reorder|delete` kèm `branch_id`.
- Việc còn treo (lúc D-01 làm xong): `count_tables` tạm trả 0 vì bảng `tables` thuộc D-03; D-03 đã nối đếm bàn thật (xem [[trang-thai-code]]).

## Màn khu vực (D-02, FE)

- `app/fe/src/views/admin/AreaListView.vue` + `components/admin/AreaFormDialog.vue`: Owner/Manager xem/thêm/sửa/sắp thứ tự/xóa khu vực của chi nhánh đang chọn (tái dùng `auth.currentBranch`/`BranchSwitcher` của A-06; chưa chọn chi nhánh → báo yêu cầu chọn ở thanh trên).
- Sắp thứ tự dùng nút lên/xuống (gọi API `reorder`) thay vì kéo thả — tránh thêm thư viện mới; kéo thả thật để dành C-14/D-05 nếu cần.
- Route `admin-areas`, path `/admin/areas` (`lib/admin-nav.ts` thêm mục "Khu vực", `managementOnly`); xóa có xác nhận, chặn 409 `area_not_empty`.

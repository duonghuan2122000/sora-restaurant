---
title: API nhân viên (danh sách / tạo / sửa)
date: 2026-12-05
tags: [cong-nghe, auth, phan-quyen, a-07]
sources: [.specify/specs/A-08/spec.md, .specify/specs/A-08/plan.md, .specify/specs/A-08/evidence/T001-testcase.md, .specify/specs/A-07/spec.md, .specify/specs/A-07/plan.md, .specify/specs/A-07/research.md, .specify/specs/A-07/contracts/staff-accounts.md, .specify/specs/A-07/evidence/T009-testcase.md, app/be/src/http/handlers/users.rs, app/be/src/routes/web.rs, app/be/tests/staff_accounts.rs]
---

# API nhân viên

Hạng mục A-07, bổ sung A-08 (trạm bếp). Route nhóm `web`, `require_roles(MANAGEMENT)` ([[kiem-vai-tro]]); phạm vi chi nhánh dùng `branch_scope` ([[kiem-chi-nhanh]]). Bảng quyền: [[vai-tro-va-quyen]].

- `GET /users`: lọc `role`, `branch`, `active`, `q`; phân trang `page`/`per_page` (≤ 100); không gồm tài khoản owner. Owner: tất cả; Manager: người có chi nhánh chung; lọc chi nhánh ngoài phạm vi → 403.
- `POST /users` (201): tên, email và/hoặc phone, mật khẩu ≥ 8, role manager|staff|kitchen, `branches` ≥ 1. Email lưu chữ thường, phone bỏ khoảng trắng, duy nhất (422 theo trường). Manager: chỉ staff/kitchen, chỉ chi nhánh trong phạm vi (403).
- `PATCH /users/{user}`: sửa một phần `name`, `email`, `phone`, `role` (chỉ Owner), `branches`. Manager chỉ đổi phần chi nhánh trong phạm vi, giữ phần ngoài; `station` được giữ khi không gửi `stations`. Không tồn tại: Owner 404, Manager 403. Không đổi `active`/mật khẩu (A-09).
- **Trạm bếp (A-08)**: `stations` = mảng `{branch_id, station}`, `station` ∈ `kitchen|bar|counter`. Chỉ vai trò kitchen có trạm; Kitchen đúng một chi nhánh và phải có trạm khi tạo / đổi vai trò sang kitchen / đổi chi nhánh / gửi `stations` (thiếu → 422); trạm ngoài phạm vi Manager → 403; kitchen → vai trò khác xóa trạm; Manager tạo vai trò manager/owner → 403. Hàm thuần `validate_kitchen` có unit test.
- Ghi `audit_logs` `user.create` / `user.update` (không có mật khẩu).

## Quyết định tự chọn
- Không tạo/sửa tài khoản owner qua API.
- Manager được tạo/sửa ngay ở A-07 với giới hạn tối thiểu để không leo quyền; A-08 đã bổ sung gán trạm bếp và test đầy đủ các ca chặn.
- A-08: mã trạm `kitchen`/`bar`/`counter` (Bếp/Bar/Quầy) tự chọn theo nghiệp vụ mục 6; không ép sửa Kitchen cũ thiếu trạm.

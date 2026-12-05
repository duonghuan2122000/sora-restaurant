---
title: API nhân viên (danh sách / tạo / sửa / khóa / mật khẩu)
date: 2026-12-05
tags: [cong-nghe, auth, phan-quyen, a-07, a-09]
sources: [.specify/specs/A-07/spec.md, .specify/specs/A-07/plan.md, .specify/specs/A-07/research.md, .specify/specs/A-07/contracts/staff-accounts.md, .specify/specs/A-07/evidence/T009-testcase.md, app/be/src/http/handlers/users.rs, app/be/src/routes/web.rs, app/be/tests/staff_accounts.rs, .specify/specs/A-09/spec.md, .specify/specs/A-09/contracts/staff-status.md, .specify/specs/A-09/evidence/T007-testcase.md, app/be/tests/staff_status.rs]
---

# API nhân viên

Hạng mục A-07. Route nhóm `web`, `require_roles(MANAGEMENT)` ([[kiem-vai-tro]]); phạm vi chi nhánh dùng `branch_scope` ([[kiem-chi-nhanh]]). Bảng quyền: [[vai-tro-va-quyen]].

- `GET /users`: lọc `role`, `branch`, `active`, `q`; phân trang `page`/`per_page` (≤ 100); không gồm tài khoản owner. Owner: tất cả; Manager: người có chi nhánh chung; lọc chi nhánh ngoài phạm vi → 403.
- `POST /users` (201): tên, email và/hoặc phone, mật khẩu ≥ 8, role manager|staff|kitchen, `branches` ≥ 1. Email lưu chữ thường, phone bỏ khoảng trắng, duy nhất (422 theo trường). Manager: chỉ staff/kitchen, chỉ chi nhánh trong phạm vi (403).
- `PATCH /users/{user}`: sửa một phần `name`, `email`, `phone`, `role` (chỉ Owner), `branches`. Manager chỉ đổi phần chi nhánh trong phạm vi, giữ phần ngoài; `station` được giữ. Không tồn tại: Owner 404, Manager 403. Không đổi `active`/mật khẩu (dùng 3 route A-09 bên dưới).
- Ghi `audit_logs` `user.create` / `user.update` (không có mật khẩu).

## Khóa/mở tài khoản, đặt lại mật khẩu (A-09)

- `POST /users/{user}/deactivate` / `activate`: đặt `users.active`; idempotent; trả `StaffAccount`. Tài khoản khóa không đăng nhập được, phiên đang mở bị đăng xuất ở yêu cầu kế tiếp vì `Accounts::find` lọc `active` ([[dang-nhap-va-phien]]).
- `POST /users/{user}/password` `{password}` (≥ 8): băm mật khẩu mới, xóa `remember_token`; cho phép với tài khoản đang khóa (vẫn khóa).
- Quyền: Owner mọi nhân viên (id không có → 404); Manager chỉ staff/kitchen có chi nhánh chung (còn lại 403); không tác động owner, không tự khóa mình (403). Hàm dùng chung `load_manageable`.
- Nhật ký: `user.deactivate`, `user.activate`, `user.reset_password` (chỉ `active`, không có mật khẩu).

## Quyết định tự chọn
- Không tạo/sửa tài khoản owner qua API.
- Manager được tạo/sửa ngay ở A-07 với giới hạn tối thiểu để không leo quyền; A-08 bổ sung gán trạm bếp và test đầy đủ các ca chặn.
- A-09: mật khẩu mới do người thao tác nhập (chưa có kênh email/SMS); khóa/đặt lại mật khẩu không thu hồi phiên theo bảng session mà dựa vào `active` (khóa) và xóa `remember_token` (mật khẩu); phiên cookie đang mở của người bị đặt lại mật khẩu (không khóa) hết hạn theo vòng đời session.

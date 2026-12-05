---
title: Kiểm vai trò theo nhóm route
date: 2026-12-05
tags: [cong-nghe, auth, phan-quyen, a-04]
sources: [.specify/specs/A-04/spec.md, .specify/specs/A-04/plan.md, .specify/specs/A-04/research.md, .specify/specs/A-04/evidence/T005-testcase.md, app/be/src/http/middleware/roles.rs, app/be/src/routes/web.rs, app/be/tests/roles.rs]
---

# Kiểm vai trò theo nhóm route

Hạng mục A-04: middleware chung để khai báo vai trò được phép ngay ở nhóm route, thay cho việc mỗi handler tự kiểm. Bảng quyền nghiệp vụ: [[vai-tro-va-quyen]]; đăng nhập/phiên: [[dang-nhap-va-phien]].

## Cách dùng

```rust
use crate::http::middleware::roles::{require_roles, SERVICE};

route.middleware(require_roles(SERVICE)).group(|route| { /* ... */ });
```

- Code: `app/be/src/http/middleware/roles.rs` — `enum Role` (owner/manager/staff/kitchen), `Role::parse`, `allows(role, nhóm)`, middleware `require_roles(&'static [Role])` (tham số đặt sau `next`, theo docs framework "Middleware parameters").
- Nhóm dùng chung: `OWNER`; `MANAGEMENT` (Owner + Manager); `SERVICE` (Owner + Manager + Staff); `KITCHEN` (Owner + Manager + Kitchen); `STAFF_ANY` (cả 4).
- Chỉ dùng cho route có session — tức nhóm `web` (nhóm `api` không có session, xem [[dang-nhap-va-phien]]).

## Hành vi

- Chưa đăng nhập, hoặc tài khoản bị khóa giữa phiên (provider `Accounts` lọc `active`) → 401 `unauthenticated`.
- Vai trò không thuộc nhóm, hoặc giá trị lạ → 403 `forbidden`, "Bạn không có quyền thực hiện thao tác này." (deny by default).
- Nhóm lồng nhau phải thỏa mọi lớp.
- Không kiểm chi nhánh được giao — đó là A-05, xem [[kiem-chi-nhanh]].

## Đã áp dụng

- `/uploads/presign`, `/uploads/confirm` → `MANAGEMENT` (trước đó chưa phân quyền). Staff/Kitchen bị 403. Xem [[luu-tru-file]].

## Lưu ý khi viết test

Cột `users.role` mặc định là `staff`: `create!(User { .. })` không ghi `role` sẽ ra staff và bị 403 ở route `MANAGEMENT` — `tests/uploads.rs` đã phải thêm `role: "owner"`.

## Kiểm chứng

`app/be/tests/roles.rs` (4 test tích hợp) + 2 unit test trong module; bằng chứng `.specify/specs/A-04/evidence/`. fmt, clippy, `cargo test` toàn bộ qua.

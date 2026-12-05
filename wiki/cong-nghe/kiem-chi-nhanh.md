---
title: Kiểm chi nhánh được giao
date: 2026-12-05
tags: [cong-nghe, auth, phan-quyen, a-05]
sources: [.specify/specs/A-05/spec.md, .specify/specs/A-05/plan.md, .specify/specs/A-05/research.md, .specify/specs/A-05/evidence/T006-testcase.md, app/be/src/http/middleware/branches.rs, app/be/src/http/handlers/auth.rs, app/be/src/routes/web.rs, app/be/tests/branches_access.rs]
---

# Kiểm chi nhánh được giao

Hạng mục A-05: cơ chế chung kiểm người dùng có quyền trên chi nhánh đang truy cập. Lớp này chạy **sau** [[kiem-vai-tro]] (A-04). Bảng quyền nghiệp vụ: [[vai-tro-va-quyen]].

## Cách dùng

```rust
use crate::http::middleware::branches::require_branch;
use crate::http::middleware::roles::{require_roles, SERVICE};

route.middleware(require_roles(SERVICE)).middleware(require_branch).group(|route| {
    route.get("/branches/{branch}/tables", tables::index);
});
```

- Code: `app/be/src/http/middleware/branches.rs`.
  - `require_branch`: middleware, đọc tham số `{branch}` theo tên (`Params<BranchParam>`), nên dùng được với route có thêm tham số khác.
  - `branch_access(&user, branch_id)`: dùng trong handler/dịch vụ khi chi nhánh không nằm trên đường dẫn (ví dụ lấy từ bàn, đơn).
  - `branch_scope(&user)` → `BranchScope::All` (Owner) | `Only(ids)` để lọc danh sách nhiều chi nhánh (A-07, báo cáo…).
- Điểm truy cập: `GET /auth/branches/{branch}` (nhóm `web`, `STAFF_ANY` + `require_branch`) → `{id, code, name, station}` — chi nhánh làm việc, dùng cho A-06.

## Hành vi

- Owner (đúng chuỗi `owner`): mọi chi nhánh, không cần dòng `user_branches`; chi nhánh không tồn tại → 404 `not_found`.
- Manager/Staff/Kitchen: chỉ chi nhánh có dòng `user_branches`; không được giao → 403 `forbidden` "Bạn không được giao chi nhánh này." — kể cả khi chi nhánh không tồn tại (không lộ thông tin).
- `{branch}` không phải số → 404 (framework).
- Kiểm mỗi yêu cầu, không lưu tạm: gỡ giao giữa phiên có hiệu lực ngay.
- Không kiểm trạng thái chi nhánh (tạm ngưng/đóng) — việc của từng chức năng. Không kiểm trạm bếp (A-08).

## Quyết định

- Không dùng `#[policy]` của framework: cần model `Branch` (chưa có tới B-03) và thông báo mặc định tiếng Anh.
- Không có cách đăng ký route chỉ cho test → thêm endpoint thật nhỏ `GET /auth/branches/{branch}` để kiểm thử và phục vụ A-06.

## Kiểm chứng

`app/be/tests/branches_access.rs` (7 test tích hợp: staff A đọc B → 403, manager nhiều chi nhánh, owner 404, không lộ tồn tại, trạm kitchen, 401, gỡ giao giữa phiên) + 2 unit test; bằng chứng `.specify/specs/A-05/evidence/`. fmt, clippy, `cargo test` toàn bộ qua.

## Lưu ý môi trường

`build-dir` dùng chung (`.cargo/config.toml`) bị các worktree chạy song song ghi đè → lỗi biên dịch giả (module "không tồn tại"). Khi chạy song song, đặt `CARGO_BUILD_BUILD_DIR` riêng và DB test riêng.

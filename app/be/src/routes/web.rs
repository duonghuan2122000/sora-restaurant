use laravel::prelude::*;

use crate::http::handlers::{auth, uploads, users};
use crate::http::middleware::branches::require_branch;
use crate::http::middleware::roles::{MANAGEMENT, STAFF_ANY, require_roles};

/// Route nhóm `web` (có session + CSRF): đăng nhập bằng cookie session cho frontend tách riêng.
pub fn routes(route: &mut Router) {
    route.get("/auth/csrf", auth::csrf);
    route.post("/auth/login", auth::login);
    route.get("/auth/me", auth::me);
    route.post("/auth/logout", auth::logout);

    // Chi nhánh làm việc: mọi vai trò nội bộ, chỉ chi nhánh được giao (Owner: mọi chi nhánh) — A-05.
    route
        .middleware(require_roles(STAFF_ANY))
        .middleware(require_branch)
        .group(|route| {
            route.get("/auth/branches/{branch}", auth::branch);
        });

    // Quản lý nhân viên (A-07): Owner + Manager; phạm vi chi nhánh kiểm trong handler.
    route.middleware(require_roles(MANAGEMENT)).group(|route| {
        route.get("/users", users::index);
        route.post("/users", users::store);
        route.patch("/users/{user}", users::update);
    });

    // Tải ảnh lên dùng chung (N-21): cần session nên nằm ở nhóm web; chỉ Owner + Manager (A-04).
    route.middleware(require_roles(MANAGEMENT)).group(|route| {
        route.post("/uploads/presign", uploads::presign);
        route.post("/uploads/confirm", uploads::confirm);
    });
}

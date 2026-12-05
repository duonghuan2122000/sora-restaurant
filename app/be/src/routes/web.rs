use laravel::prelude::*;

use crate::http::handlers::{auth, uploads};
use crate::http::middleware::roles::{MANAGEMENT, require_roles};

/// Route nhóm `web` (có session + CSRF): đăng nhập bằng cookie session cho frontend tách riêng.
pub fn routes(route: &mut Router) {
    route.get("/auth/csrf", auth::csrf);
    route.post("/auth/login", auth::login);
    route.get("/auth/me", auth::me);
    route.post("/auth/logout", auth::logout);

    // Tải ảnh lên dùng chung (N-21): cần session nên nằm ở nhóm web; chỉ Owner + Manager (A-04).
    route.middleware(require_roles(MANAGEMENT)).group(|route| {
        route.post("/uploads/presign", uploads::presign);
        route.post("/uploads/confirm", uploads::confirm);
    });
}

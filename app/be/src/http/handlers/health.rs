use laravel::prelude::*;
use serde::Serialize;

#[derive(Serialize)]
pub struct Health {
    status: &'static str,
    app: &'static str,
    version: &'static str,
}

/// GET /api/health — frontend dùng để kiểm tra kết nối tới backend.
pub async fn show() -> Json<Health> {
    Json(Health {
        status: "ok",
        app: "Sora Restaurant",
        version: env!("CARGO_PKG_VERSION"),
    })
}

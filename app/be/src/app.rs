use laravel::Application;
use laravel::foundation::ApplicationBuilder;

use crate::routes;

/// Cấu hình ứng dụng: migration, schema, route API, kênh broadcasting.
/// Backend chỉ phục vụ API JSON; giao diện nằm ở frontend riêng (`app/fe`).
pub fn configure() -> ApplicationBuilder {
    Application::configure()
        .with_migrations(laravel::db::migrations!("database/migrations"))
        .with_schema(laravel::db::schema!("database/schema"))
        .with_routing(|routing, _| {
            routing.api(routes::api::routes).channels(routes::channels::routes);
        })
}

use laravel::Application;
use laravel::foundation::ApplicationBuilder;
use laravel::model;

use crate::models::User;
use crate::routes;

/// Cấu hình ứng dụng: migration, schema, xác thực session, route API/web, kênh broadcasting.
/// Backend chỉ phục vụ API JSON; giao diện nằm ở frontend riêng (`app/fe`).
pub fn configure() -> ApplicationBuilder {
    Application::configure()
        .with_migrations(laravel::db::migrations!("database/migrations"))
        .with_schema(laravel::db::schema!("database/schema"))
        .with_auth(|auth, _| {
            auth.session::<model::Users<User>>();
        })
        .with_errors(|errors, _| crate::http::error::configure(errors))
        .with_routing(|routing, _| {
            routing
                .api(routes::api::routes)
                .web(routes::web::routes)
                .channels(routes::channels::routes);
        })
}

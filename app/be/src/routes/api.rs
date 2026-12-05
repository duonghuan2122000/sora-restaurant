use laravel::prelude::*;

use crate::http::handlers::health;

// Mỗi làn trong docs/lo-trinh.md một module riêng; thêm route của làn nào thì chỉ sửa module đó.
pub mod accounts;
pub mod approvals;
pub mod brand;
pub mod calls;
pub mod customer;
pub mod kds;
pub mod menu;
pub mod orders;
pub mod overrides;
pub mod pricing;
pub mod realtime;
pub mod reports;
pub mod service;
pub mod tables;

/// Route API, tự có tiền tố /api.
pub fn routes(route: &mut Router) {
    route.get("/health", health::show);

    accounts::routes(route);
    brand::routes(route);
    menu::routes(route);
    tables::routes(route);
    overrides::routes(route);
    customer::routes(route);
    orders::routes(route);
    service::routes(route);
    kds::routes(route);
    calls::routes(route);
    realtime::routes(route);
    reports::routes(route);
    pricing::routes(route);
    approvals::routes(route);
}

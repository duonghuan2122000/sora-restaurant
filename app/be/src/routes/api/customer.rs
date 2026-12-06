use laravel::prelude::*;

use crate::http::handlers::customer_sessions;

/// Route của làn F — Khách xem menu & giỏ.
pub fn routes(route: &mut Router) {
    route.post("/customer/scan/{token}", customer_sessions::scan);
}

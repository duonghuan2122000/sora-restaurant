use laravel::prelude::*;

use crate::http::handlers::service_requests;

/// Route của làn G — Gọi nhân viên.
pub fn routes(route: &mut Router) {
    route.post("/customer/sessions/{token}/service-requests", service_requests::create);
}

use laravel::prelude::*;

use crate::http::handlers::health;

/// Route API, tự có tiền tố /api.
pub fn routes(route: &mut Router) {
    route.get("/health", health::show);
}

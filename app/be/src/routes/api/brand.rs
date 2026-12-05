use laravel::prelude::*;

use crate::http::handlers::brand;

/// Route của làn B — Thương hiệu & chi nhánh.
pub fn routes(route: &mut Router) {
    route.get("/brand", brand::show);
}

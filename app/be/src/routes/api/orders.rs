use laravel::prelude::*;

use crate::http::handlers::orders;

/// Route của làn H — Gửi đơn & đơn của bàn.
pub fn routes(route: &mut Router) {
    route.post("/customer/sessions/{token}/orders", orders::create);
    route.get("/customer/sessions/{token}/orders", orders::list);
}

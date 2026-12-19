use laravel::prelude::*;

use crate::http::handlers::{customer_menu, customer_sessions};

/// Route của làn F — Khách xem menu & giỏ.
pub fn routes(route: &mut Router) {
    route.post("/customer/scan/{token}", customer_sessions::scan);
    route.get("/customer/sessions/{token}/menu", customer_menu::show);
    // D-09: QR chung chi nhánh — menu chỉ xem theo mã chi nhánh, không tạo phiên bàn.
    route.get("/customer/branches/{code}/menu", customer_menu::branch_menu);
}

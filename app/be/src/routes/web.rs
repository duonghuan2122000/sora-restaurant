use laravel::prelude::*;

use crate::http::handlers::{
    areas, auth, branch_hours, branch_item_hours, branch_item_overrides, branch_item_prices, branch_item_sold_out,
    branch_option_sold_out, branch_settings, branches, brand, categories, item_option_groups, kitchen_items,
    menu_item_status, menu_items, option_groups, orders, own_items, pricing, reports, service_batches,
    service_requests, table_map, table_sessions, tables, uploads, users,
};
use crate::http::middleware::branches::require_branch;
use crate::http::middleware::menu_cache::bump_menu_cache;
use crate::http::middleware::roles::{KITCHEN, MANAGEMENT, OWNER, SERVICE, STAFF_ANY, require_roles};

/// Route nhóm `web` (có session + CSRF): đăng nhập bằng cookie session cho frontend tách riêng.
pub fn routes(route: &mut Router) {
    route.get("/auth/csrf", auth::csrf);
    route.post("/auth/login", auth::login);
    route.get("/auth/me", auth::me);
    route.post("/auth/logout", auth::logout);

    // Chi nhánh làm việc: mọi vai trò nội bộ, chỉ chi nhánh được giao (Owner: mọi chi nhánh) — A-05.
    route
        .middleware(require_roles(STAFF_ANY))
        .middleware(require_branch)
        .group(|route| {
            route.get("/auth/branches/{branch}", auth::branch);
        });

    // Lượt gọi chờ xác nhận + xác nhận (S-01): Owner/Manager/Staff, đúng chi nhánh được giao.
    route
        .middleware(require_roles(SERVICE))
        .middleware(require_branch)
        .group(|route| {
            route.get("/branches/{branch}/order-batches/pending", service_batches::pending);
            route.post(
                "/branches/{branch}/order-batches/{id}/confirm",
                service_batches::confirm,
            );
            route.patch("/branches/{branch}/order-batches/{id}", service_batches::update);
            // Hủy món (S-05): món chờ NV hủy được; món đang làm chỉ Manager/Owner + lý do (BR-09).
            route.post("/branches/{branch}/order-items/{id}/cancel", service_batches::cancel);
            // Chờ bưng + đánh dấu Đã phục vụ (S-10).
            route.get("/branches/{branch}/order-items/ready", service_batches::ready_items);
            route.post("/branches/{branch}/order-items/{id}/serve", service_batches::serve);
            // Phiên bàn + đóng bàn (S-07).
            route.get("/branches/{branch}/table-map", table_map::index);
            route.get("/branches/{branch}/sessions", table_sessions::index);
            route.post("/branches/{branch}/sessions/{id}/close", table_sessions::close);
            route.post("/branches/{branch}/sessions/{id}/move", table_sessions::move_table);
            route.post("/branches/{branch}/sessions/{id}/merge", table_sessions::merge);
            route.post("/branches/{branch}/tables/{table}/open-session", table_sessions::open);
            // Thêm món hộ khách (S-15): lượt gọi `source = staff` trong phiên đang mở.
            route.post("/branches/{branch}/sessions/{id}/orders", orders::staff_create);
            // Xử lý yêu cầu gọi nhân viên (G-03): danh sách đang mở, tiếp nhận, xử lý xong.
            route.get("/branches/{branch}/service-requests", service_requests::index);
            route.post(
                "/branches/{branch}/service-requests/{id}/acknowledge",
                service_requests::acknowledge,
            );
            route.post(
                "/branches/{branch}/service-requests/{id}/resolve",
                service_requests::resolve,
            );
        });

    // Món cần làm theo trạm (K-01): Owner/Manager/Kitchen, đúng chi nhánh được giao.
    route
        .middleware(require_roles(KITCHEN))
        .middleware(require_branch)
        .group(|route| {
            route.get("/branches/{branch}/kitchen/items", kitchen_items::index);
            // K-05: ngưỡng cảnh báo bếp cho thẻ quá giờ.
            route.get("/branches/{branch}/kitchen/settings", kitchen_items::settings);
            // K-03: Đang làm ↔ Sẵn sàng.
            route.post("/branches/{branch}/kitchen/items/{id}/ready", kitchen_items::ready);
            route.post(
                "/branches/{branch}/kitchen/batches/{id}/ready",
                kitchen_items::batch_ready,
            );
            route.post("/branches/{branch}/kitchen/items/undo", kitchen_items::undo);
        });

    // Mở lại phiên bàn trong 10 phút (S-08): chỉ Manager/Owner.
    route
        .middleware(require_roles(MANAGEMENT))
        .middleware(require_branch)
        .group(|route| {
            route.post("/branches/{branch}/sessions/{id}/reopen", table_sessions::reopen);
        });

    // Quản lý nhân viên (A-07): Owner + Manager; phạm vi chi nhánh kiểm trong handler.
    route.middleware(require_roles(MANAGEMENT)).group(|route| {
        route.get("/users", users::index);
        route.post("/users", users::store);
        route.patch("/users/{user}", users::update);
        // Khóa/mở tài khoản, đặt lại mật khẩu (A-09).
        route.post("/users/{user}/deactivate", users::deactivate);
        route.post("/users/{user}/activate", users::activate);
        route.post("/users/{user}/password", users::reset_password);
    });

    // Tải ảnh lên dùng chung (N-21): cần session nên nằm ở nhóm web; chỉ Owner + Manager (A-04).
    route.middleware(require_roles(MANAGEMENT)).group(|route| {
        route.post("/uploads/presign", uploads::presign);
        route.post("/uploads/confirm", uploads::confirm);
    });

    // Thông tin thương hiệu (B-01): chỉ Owner sửa; đọc công khai ở GET /api/brand.
    route.middleware(require_roles(OWNER)).group(|route| {
        route.put("/brand", brand::update);
    });

    // Chi nhánh (B-03): Owner tạo/sửa; Owner + Manager xem (Manager chỉ chi nhánh được giao).
    route.middleware(require_roles(OWNER)).group(|route| {
        route.post("/branches", branches::store);
        route.put("/branches/{branch}", branches::update);
    });
    // Tổng hợp doanh thu toàn chuỗi (R-09): chỉ Owner.
    route.middleware(require_roles(OWNER)).group(|route| {
        route.get("/reports/revenue/chain", reports::chain_revenue);
    });
    // Giờ mở cửa + ngày nghỉ (B-06): Owner sửa, Owner/Manager xem.
    route
        .middleware(require_roles(OWNER))
        .middleware(require_branch)
        .group(|route| {
            route.put("/branches/{branch}/hours", branch_hours::update);
        });
    // Cấu hình vận hành (B-07): cho tự gọi món, tự xác nhận, ngưỡng cảnh báo bếp — Owner sửa.
    route
        .middleware(require_roles(OWNER))
        .middleware(require_branch)
        .group(|route| {
            route.put("/branches/{branch}/settings", branch_settings::update);
        });
    // Tạm đóng / mở lại chi nhánh (B-08): Owner sửa; chặn khi còn phiên bàn mở (BR-16).
    route
        .middleware(require_roles(OWNER))
        .middleware(require_branch)
        .group(|route| {
            route.post("/branches/{branch}/pause", branches::pause);
            route.post("/branches/{branch}/reopen", branches::reopen);
        });
    route.middleware(require_roles(MANAGEMENT)).group(|route| {
        route.get("/branches", branches::index);
    });
    route
        .middleware(require_roles(MANAGEMENT))
        .middleware(require_branch)
        .group(|route| {
            route.get("/branches/{branch}", branches::show);
            route.get("/branches/{branch}/hours", branch_hours::show);
            route.get("/branches/{branch}/settings", branch_settings::show);
            // Doanh thu theo ngày của chi nhánh (R-01).
            route.get("/branches/{branch}/reports/revenue", reports::revenue);
            // Xuất CSV doanh thu, URL tạm từ bucket riêng tư (R-08).
            route.get("/branches/{branch}/reports/revenue/export", reports::export_revenue);
            // Top món bán chạy / bán ế (R-04).
            route.get("/branches/{branch}/reports/top-items", reports::top_items);
            // Báo cáo hủy món (R-06).
            route.get("/branches/{branch}/reports/cancellations", reports::cancellations);
            // Thời gian phục vụ trung bình (R-07).
            route.get("/branches/{branch}/reports/service-times", reports::service_times);
        });

    // Khu vực của chi nhánh (D-01): Owner + Manager, Manager chỉ chi nhánh được giao.
    route
        .middleware(require_roles(MANAGEMENT))
        .middleware(require_branch)
        .middleware(bump_menu_cache)
        .group(|route| {
            route.get("/branches/{branch}/areas", areas::index);
            route.post("/branches/{branch}/areas", areas::store);
            route.post("/branches/{branch}/areas/reorder", areas::reorder);
            route.put("/branches/{branch}/areas/{id}", areas::update);
            route.delete("/branches/{branch}/areas/{id}", areas::destroy);

            // Bàn của chi nhánh (D-03).
            route.get("/branches/{branch}/tables", tables::index);
            route.post("/branches/{branch}/tables", tables::store);
            route.post("/branches/{branch}/tables/bulk", tables::bulk_store);
            route.get("/branches/{branch}/tables/{id}", tables::show);
            route.put("/branches/{branch}/tables/{id}", tables::update);
            route.delete("/branches/{branch}/tables/{id}", tables::destroy);
            // Đổi QR / thu hồi token (D-06).
            route.post("/branches/{branch}/tables/{id}/rotate-qr", tables::rotate_qr);

            // Ghi đè theo chi nhánh (E-01): bật/tắt bán món của menu chung.
            route.get("/branches/{branch}/item-overrides", branch_item_overrides::index);
            route.put(
                "/branches/{branch}/item-overrides/{item}",
                branch_item_overrides::update,
            );

            // Giá riêng + Trở về giá chung (E-03).
            route.get("/branches/{branch}/item-prices", branch_item_prices::index);
            route.put("/branches/{branch}/item-prices/{item}", branch_item_prices::update);
            route.delete("/branches/{branch}/item-prices/{item}", branch_item_prices::destroy);

            // Khung giờ bán riêng theo chi nhánh (E-09).
            route.get("/branches/{branch}/item-hours", branch_item_hours::index);
            route.put("/branches/{branch}/item-hours/{item}", branch_item_hours::update);
            route.delete("/branches/{branch}/item-hours/{item}", branch_item_hours::destroy);
        });

    // Món riêng chi nhánh (P-02): tạo/sửa Nháp, gửi duyệt — Owner + Manager đúng chi nhánh.
    route
        .middleware(require_roles(MANAGEMENT))
        .middleware(require_branch)
        .group(|route| {
            route.get("/branches/{branch}/own-items", own_items::index);
            route.post("/branches/{branch}/own-items", own_items::store);
            route.put("/branches/{branch}/own-items/{id}", own_items::update);
            route.post("/branches/{branch}/own-items/{id}/submit", own_items::submit);
        });

    // Báo hết / mở bán lại món riêng chi nhánh (P-07): không cần duyệt, kể cả khi đã duyệt.
    route
        .middleware(require_roles(MANAGEMENT))
        .middleware(require_branch)
        .middleware(bump_menu_cache)
        .group(|route| {
            route.patch("/branches/{branch}/own-items/{id}/status", own_items::update_status);
        });

    // Duyệt / từ chối món riêng (P-04): chỉ Owner.
    route
        .middleware(require_roles(OWNER))
        .middleware(require_branch)
        .middleware(bump_menu_cache)
        .group(|route| {
            route.post("/branches/{branch}/own-items/{id}/approve", own_items::approve);
            route.post("/branches/{branch}/own-items/{id}/reject", own_items::reject);
        });

    // Trạng thái Tạm hết theo chi nhánh (E-05): staff và bếp cũng được gọi.
    route
        .middleware(require_roles(STAFF_ANY))
        .middleware(require_branch)
        .middleware(bump_menu_cache)
        .group(|route| {
            route.get("/branches/{branch}/sold-out", branch_item_sold_out::index);
            route.put("/branches/{branch}/sold-out/{item}", branch_item_sold_out::update);
            route.get("/branches/{branch}/option-groups", option_groups::index);
            route.get("/branches/{branch}/option-sold-out", branch_option_sold_out::index);
            route.put(
                "/branches/{branch}/option-sold-out/{option}",
                branch_option_sold_out::update,
            );
        });

    // Đọc danh mục: Manager cần để tạo món riêng (P-03).
    route.middleware(require_roles(MANAGEMENT)).group(|route| {
        route.get("/menu/categories", categories::index);
    });

    // Lịch sử giá của món (Q-07): Owner + Manager, không giới hạn theo chi nhánh được giao.
    route.middleware(require_roles(MANAGEMENT)).group(|route| {
        route.get("/menu-items/{id}/price-history", pricing::history);
    });

    // Danh mục menu chung (C-01): ghi chỉ Owner.
    route
        .middleware(require_roles(OWNER))
        .middleware(bump_menu_cache)
        .group(|route| {
            route.post("/menu/categories", categories::store);
            route.post("/menu/categories/reorder", categories::reorder);
            route.get("/menu/categories/{id}", categories::show);
            route.put("/menu/categories/{id}", categories::update);
            route.delete("/menu/categories/{id}", categories::destroy);
            // Món của menu chung (C-04).
            route.get("/menu/items", menu_items::index);
            route.post("/menu/items", menu_items::store);
            route.post("/menu/items/reorder", menu_items::reorder);
            route.post("/menu/items/bulk-price", pricing::bulk);
            route.get("/menu/items/{id}", menu_items::show);
            route.put("/menu/items/{id}", menu_items::update);
            route.delete("/menu/items/{id}", menu_items::destroy);
            route.get("/menu/items/{id}/price-overrides", pricing::overrides);
            route.put("/menu/items/{id}/base-price", pricing::update_base);
            route.patch("/menu/items/{id}/status", menu_item_status::update);
            // Nhân bản món (C-15).
            route.post("/menu/items/{id}/duplicate", menu_items::duplicate);
            // Gắn/bỏ/sắp nhóm tùy chọn vào món (C-11).
            route.get("/menu/items/{id}/option-groups", item_option_groups::index);
            route.post("/menu/items/{id}/option-groups", item_option_groups::attach);
            route.post("/menu/items/{id}/option-groups/reorder", item_option_groups::reorder);
            route.delete("/menu/items/{id}/option-groups/{group}", item_option_groups::detach);

            // Nhóm tùy chọn & lựa chọn dùng chung (C-09).
            route.get("/menu/option-groups", option_groups::index);
            route.post("/menu/option-groups", option_groups::store);
            route.get("/menu/option-groups/{id}", option_groups::show);
            route.put("/menu/option-groups/{id}", option_groups::update);
            route.delete("/menu/option-groups/{id}", option_groups::destroy);
            route.post("/menu/option-groups/{group}/options", option_groups::option_store);
            route.put("/menu/option-groups/{group}/options/{id}", option_groups::option_update);
            route.post(
                "/menu/option-groups/{group}/options/reorder",
                option_groups::option_reorder,
            );
            route.delete(
                "/menu/option-groups/{group}/options/{id}",
                option_groups::option_destroy,
            );
        });
}

//! H-08: `POST /api/customer/sessions/{token}/items/{id}/cancel` — khách tự hủy món Chờ xác nhận.
use laravel::db;
use laravel::testing::prelude::*;

/// Tạo chi nhánh + bàn + phiên mở + món gốc; trả (session_id, token, item_id).
async fn session(code: &str) -> (i64, String, i64) {
    db::query!("INSERT INTO branches (code, name, status) VALUES ({code}, {code}, 'active')")
        .insert()
        .await
        .unwrap();
    let branch: i64 = db::query!("SELECT id FROM branches WHERE code = {code}")
        .scalar::<i64>()
        .await
        .unwrap()
        .unwrap();
    db::query!(
        "INSERT INTO areas (branch_id, name, name_key, sort, created_at, updated_at) \
         VALUES ({branch}, 'Sảnh', 'sanh', 1, NOW(), NOW())"
    )
    .insert()
    .await
    .unwrap();
    let area: i64 = db::query!("SELECT id FROM areas WHERE branch_id = {branch}")
        .scalar::<i64>()
        .await
        .unwrap()
        .unwrap();
    let qr = format!("tok-{code}-aaaaaaaaaaaa");
    db::query!(
        "INSERT INTO tables (branch_id, area_id, name, name_key, seats, qr_token, active, created_at, updated_at) \
         VALUES ({branch}, {area}, 'B01', 'b01', 4, {qr}, 1, NOW(), NOW())"
    )
    .insert()
    .await
    .unwrap();
    let table: i64 = db::query!("SELECT id FROM tables WHERE qr_token = {qr}")
        .scalar::<i64>()
        .await
        .unwrap()
        .unwrap();
    let token = format!("sess-{code}-token-aaaaaaaaaaaa");
    db::query!(
        "INSERT INTO table_sessions (branch_id, table_id, token, status, opened_at, created_at, updated_at) \
         VALUES ({branch}, {table}, {token}, 'open', NOW(), NOW(), NOW())"
    )
    .insert()
    .await
    .unwrap();
    let id: i64 = db::query!("SELECT id FROM table_sessions WHERE token = {token}")
        .scalar::<i64>()
        .await
        .unwrap()
        .unwrap();
    db::query!("INSERT INTO categories (name, name_key, created_at, updated_at) VALUES ({code}, {code}, NOW(), NOW())")
        .insert()
        .await
        .unwrap();
    let category: i64 = db::query!("SELECT id FROM categories WHERE name_key = {code}")
        .scalar::<i64>()
        .await
        .unwrap()
        .unwrap();
    db::query!(
        "INSERT INTO menu_items (category_id, name, name_key, price, created_at, updated_at) \
         VALUES ({category}, {code}, {code}, 1000, NOW(), NOW())"
    )
    .insert()
    .await
    .unwrap();
    let item: i64 = db::query!("SELECT id FROM menu_items WHERE name_key = {code}")
        .scalar::<i64>()
        .await
        .unwrap()
        .unwrap();
    (id, token, item)
}

async fn batch(session: i64, key: &str, status: &str) -> i64 {
    db::query!(
        "INSERT INTO order_batches (session_id, idempotency_key, status, created_at, updated_at) \
         VALUES ({session}, {key}, {status}, NOW(), NOW())"
    )
    .insert()
    .await
    .unwrap();
    db::query!("SELECT id FROM order_batches WHERE idempotency_key = {key}")
        .scalar::<i64>()
        .await
        .unwrap()
        .unwrap()
}

/// Chèn món và trả id món.
async fn line(batch: i64, item: i64, name: &str, qty: i32, line_total: i64, status: &str) -> i64 {
    db::query!(
        "INSERT INTO order_items (batch_id, item_id, item_name_snapshot, unit_price_snapshot, qty, line_total, status, \
         created_at, updated_at) VALUES ({batch}, {item}, {name}, 1000, {qty}, {line_total}, {status}, NOW(), NOW())"
    )
    .insert()
    .await
    .unwrap();
    db::query!(
        "SELECT id FROM order_items WHERE batch_id = {batch} AND item_name_snapshot = {name} ORDER BY id DESC LIMIT 1"
    )
    .scalar::<i64>()
    .await
    .unwrap()
    .unwrap()
}

#[laravel::test]
async fn huy_mon_cho_xac_nhan_thanh_cong(app: Application) {
    let (sid, token, item) = session("cx-a").await;
    let b = batch(sid, "cx-a-1", "pending").await;
    line(b, item, "Phở", 1, 1000, "pending").await;
    let target = line(b, item, "Trà", 2, 2000, "pending").await;

    app.post(format!("/api/customer/sessions/{token}/items/{target}/cancel"))
        .await
        .assert_status(200)
        .assert_json_path("id", target)
        .assert_json_path("status", "cancelled")
        .assert_json_path("cancel_reason", "Khách tự hủy");

    let row = db::query!(
        "SELECT status, cancel_reason, cancelled_by, cancelled_at IS NOT NULL AS has_time FROM order_items WHERE id = {target}"
    )
    .select_one()
    .await
    .unwrap()
    .unwrap();
    assert_eq!(row.try_get::<String>("status").unwrap(), "cancelled");
    assert_eq!(
        row.try_get::<Option<String>>("cancel_reason").unwrap().as_deref(),
        Some("Khách tự hủy")
    );
    assert_eq!(row.try_get::<Option<i64>>("cancelled_by").unwrap(), None);
    assert_eq!(row.try_get::<i64>("has_time").unwrap(), 1);

    // Tổng tham khảo không còn cộng món đã hủy.
    app.get(format!("/api/customer/sessions/{token}/orders"))
        .await
        .assert_status(200)
        .assert_json_path("total", 1000);

    // Có dấu vết trong audit_logs, không gắn người dùng (khách).
    let branch_id: i64 = db::query!("SELECT branch_id FROM table_sessions WHERE id = {sid}")
        .scalar::<i64>()
        .await
        .unwrap()
        .unwrap();
    let log = db::query!(
        "SELECT branch_id, user_id, entity_id FROM audit_logs WHERE action = 'order_item.cancel' AND entity = 'order_item'"
    )
    .select_one()
    .await
    .unwrap()
    .unwrap();
    assert_eq!(log.try_get::<Option<i64>>("branch_id").unwrap(), Some(branch_id));
    assert_eq!(log.try_get::<Option<i64>>("user_id").unwrap(), None);
    assert_eq!(
        log.try_get::<Option<String>>("entity_id").unwrap(),
        Some(target.to_string())
    );
}

#[laravel::test]
async fn tu_choi_tu_dang_lam_tro_di(app: Application) {
    let (sid, token, item) = session("cx-b").await;
    let b = batch(sid, "cx-b-1", "pending").await;
    for status in ["cooking", "ready", "served", "cancelled"] {
        let id = line(b, item, status, 1, 1000, status).await;
        app.post(format!("/api/customer/sessions/{token}/items/{id}/cancel"))
            .await
            .assert_status(409)
            .assert_json_path("code", "item_not_cancellable");
        let now: String = db::query!("SELECT status FROM order_items WHERE id = {id}")
            .scalar::<String>()
            .await
            .unwrap()
            .unwrap();
        assert_eq!(now, status, "trạng thái món {status} không được đổi");
    }
}

#[laravel::test]
async fn tu_choi_khi_luot_goi_da_xac_nhan(app: Application) {
    let (sid, token, item) = session("cx-c").await;
    let b = batch(sid, "cx-c-1", "confirmed").await;
    let id = line(b, item, "Phở", 1, 1000, "pending").await;
    app.post(format!("/api/customer/sessions/{token}/items/{id}/cancel"))
        .await
        .assert_status(409)
        .assert_json_path("code", "item_not_cancellable");
    let now: String = db::query!("SELECT status FROM order_items WHERE id = {id}")
        .scalar::<String>()
        .await
        .unwrap()
        .unwrap();
    assert_eq!(now, "pending");
}

#[laravel::test]
async fn khong_lo_mon_phien_khac_va_sai_token(app: Application) {
    let (sid_a, token_a, item_a) = session("cx-d").await;
    let (sid_b, _token_b, item_b) = session("cx-e").await;
    let ba = batch(sid_a, "cx-d-1", "pending").await;
    let bb = batch(sid_b, "cx-e-1", "pending").await;
    line(ba, item_a, "Của A", 1, 1000, "pending").await;
    let other = line(bb, item_b, "Của B", 1, 1000, "pending").await;

    app.post(format!("/api/customer/sessions/{token_a}/items/{other}/cancel"))
        .await
        .assert_status(404)
        .assert_json_path("code", "item_not_found");
    let now: String = db::query!("SELECT status FROM order_items WHERE id = {other}")
        .scalar::<String>()
        .await
        .unwrap()
        .unwrap();
    assert_eq!(now, "pending");

    app.post(format!("/api/customer/sessions/khong-co/items/{other}/cancel"))
        .await
        .assert_status(404)
        .assert_json_path("code", "invalid_session_token");
}

#[laravel::test]
async fn phien_dong_tra_409_session_closed(app: Application) {
    let (sid, token, item) = session("cx-f").await;
    let b = batch(sid, "cx-f-1", "pending").await;
    let id = line(b, item, "Phở", 1, 1000, "pending").await;
    db::query!("UPDATE table_sessions SET status = 'closed', closed_at = NOW() WHERE id = {sid}")
        .update()
        .await
        .unwrap();
    app.post(format!("/api/customer/sessions/{token}/items/{id}/cancel"))
        .await
        .assert_status(409)
        .assert_json_path("code", "session_closed");
}

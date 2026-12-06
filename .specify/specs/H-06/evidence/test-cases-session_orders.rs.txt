//! H-06: `GET /api/customer/sessions/{token}/orders` — đơn của bàn.
use laravel::db;
use laravel::testing::prelude::*;

/// Tạo chi nhánh + bàn + phiên + món gốc; trả (session_id, token, item_id).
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

async fn batch(session: i64, key: &str) -> i64 {
    db::query!(
        "INSERT INTO order_batches (session_id, idempotency_key, created_at, updated_at) \
         VALUES ({session}, {key}, NOW(), NOW())"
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

async fn line(batch: i64, item: i64, name: &str, qty: i32, line_total: i64, status: &str) {
    db::query!(
        "INSERT INTO order_items (batch_id, item_id, item_name_snapshot, unit_price_snapshot, qty, line_total, status, \
         created_at, updated_at) VALUES ({batch}, {item}, {name}, 1000, {qty}, {line_total}, {status}, NOW(), NOW())"
    )
    .insert()
    .await
    .unwrap();
}

#[laravel::test]
async fn tra_moi_luot_goi_va_tong_khong_tinh_mon_huy(app: Application) {
    let (sid, token, item) = session("ord-a").await;
    let b1 = batch(sid, "ord-a-1").await;
    let b2 = batch(sid, "ord-a-2").await;
    line(b1, item, "Phở", 2, 2000, "cooking").await;
    line(b1, item, "Trà", 1, 1000, "cancelled").await;
    line(b2, item, "Bún", 3, 3000, "pending").await;

    app.get(format!("/api/customer/sessions/{token}/orders"))
        .await
        .assert_status(200)
        .assert_json_path("session.status", "open")
        .assert_json_path("batches.0.id", b1)
        .assert_json_path("batches.0.items.0.name", "Phở")
        .assert_json_path("batches.0.items.1.status", "cancelled")
        .assert_json_path("batches.1.items.0.qty", 3)
        .assert_json_path("total", 5000);
}

#[laravel::test]
async fn khong_lo_don_phien_khac(app: Application) {
    let (sid_a, token_a, item_a) = session("ord-b").await;
    let (sid_b, _token_b, item_b) = session("ord-c").await;
    let ba = batch(sid_a, "ord-b-1").await;
    let bb = batch(sid_b, "ord-c-1").await;
    line(ba, item_a, "Của A", 1, 1000, "pending").await;
    line(bb, item_b, "Của B", 1, 1000, "pending").await;

    app.get(format!("/api/customer/sessions/{token_a}/orders"))
        .await
        .assert_status(200)
        .assert_json_path("total", 1000)
        .assert_json_path("batches.0.items.0.name", "Của A")
        .assert_json_path_where("batches", |b: Vec<serde_json::Value>| b.len() == 1);
}

#[laravel::test]
async fn phien_chua_co_don_tra_rong_va_token_sai_404(app: Application) {
    let (_sid, token, _item) = session("ord-d").await;
    app.get(format!("/api/customer/sessions/{token}/orders"))
        .await
        .assert_status(200)
        .assert_json_path("total", 0)
        .assert_json_path_where("batches", |b: Vec<serde_json::Value>| b.is_empty());

    app.get("/api/customer/sessions/khong-co/orders")
        .await
        .assert_status(404);
}

//! H-03: `POST /api/customer/sessions/{token}/orders` — gửi lượt gọi.
use laravel::db;
use laravel::testing::prelude::*;
use serde_json::{Value, json};

/// Dựng chi nhánh, danh mục, 1 món 30.000đ và phiên mở; trả `(token, item_id)`.
async fn setup(code: &str, auto_confirm: bool) -> (String, i64) {
    db::query!(
        "INSERT INTO branches (code, name, status, auto_confirm) VALUES ({code}, {code}, 'active', {auto_confirm})"
    )
    .insert()
    .await
    .unwrap();
    let branch: i64 = db::query!("SELECT id FROM branches WHERE code = {code}")
        .scalar::<i64>()
        .await
        .unwrap()
        .unwrap();
    db::query!("INSERT INTO areas (branch_id, name, name_key, sort, created_at, updated_at) VALUES ({branch}, 'S', 's', 1, NOW(), NOW())")
        .insert()
        .await
        .unwrap();
    let area: i64 = db::query!("SELECT id FROM areas WHERE branch_id = {branch}")
        .scalar::<i64>()
        .await
        .unwrap()
        .unwrap();
    let qr = format!("qr-{code}-aaaaaaaaaaaaaaaa");
    db::query!("INSERT INTO tables (branch_id, area_id, name, name_key, seats, qr_token, active, created_at, updated_at) VALUES ({branch}, {area}, 'B1', 'b1', 4, {qr}, 1, NOW(), NOW())")
        .insert()
        .await
        .unwrap();
    let table: i64 = db::query!("SELECT id FROM tables WHERE qr_token = {qr}")
        .scalar::<i64>()
        .await
        .unwrap()
        .unwrap();
    let token = format!("sess-{code}-aaaaaaaaaaaaaaaa");
    db::query!("INSERT INTO table_sessions (branch_id, table_id, token, status, opened_at, created_at, updated_at) VALUES ({branch}, {table}, {token}, 'open', NOW(), NOW(), NOW())")
        .insert()
        .await
        .unwrap();
    db::query!("INSERT INTO categories (name, name_key, sort, visible, created_at, updated_at) VALUES ('N', 'n', 1, 1, NOW(), NOW())")
        .insert()
        .await
        .unwrap();
    let cat: i64 = db::query!("SELECT MAX(id) FROM categories")
        .scalar::<i64>()
        .await
        .unwrap()
        .unwrap();
    db::query!("INSERT INTO menu_items (category_id, name, name_key, price, station, status, sort, created_at, updated_at) VALUES ({cat}, 'Phở', 'pho', 30000, 'bar', 'on_sale', 1, NOW(), NOW())")
        .insert()
        .await
        .unwrap();
    let item: i64 = db::query!("SELECT MAX(id) FROM menu_items")
        .scalar::<i64>()
        .await
        .unwrap()
        .unwrap();
    (token, item)
}

fn body(key: &str, lines: Value) -> Value {
    json!({"idempotency_key": key, "lines": lines})
}

async fn count(table: &str) -> i64 {
    match table {
        "order_batches" => db::query!("SELECT COUNT(*) FROM order_batches").scalar::<i64>().await,
        _ => db::query!("SELECT COUNT(*) FROM order_items").scalar::<i64>().await,
    }
    .unwrap()
    .unwrap()
}

#[laravel::test]
async fn gui_thanh_cong_pending_va_snapshot(app: Application) {
    let (token, item) = setup("os1", false).await;
    app.post(format!("/api/customer/sessions/{token}/orders"))
        .json(body(
            "key-0000001",
            json!([{"item_id": item, "qty": 2, "seen_price": 30000}]),
        ))
        .await
        .assert_status(201)
        .assert_json_path("status", "pending")
        .assert_json_path("replayed", false);
    let (name, total): (String, i64) = (
        db::query!("SELECT item_name_snapshot FROM order_items")
            .scalar::<String>()
            .await
            .unwrap()
            .unwrap(),
        db::query!("SELECT line_total FROM order_items")
            .scalar::<i64>()
            .await
            .unwrap()
            .unwrap(),
    );
    assert_eq!((name.as_str(), total), ("Phở", 60000));
}

#[laravel::test]
async fn gui_lai_cung_khoa_khong_tao_trung(app: Application) {
    let (token, item) = setup("os2", false).await;
    let url = format!("/api/customer/sessions/{token}/orders");
    let b = body("key-0000002", json!([{"item_id": item, "qty": 1}]));
    app.post(&url).json(b.clone()).await.assert_status(201);
    app.post(&url)
        .json(b)
        .await
        .assert_status(200)
        .assert_json_path("replayed", true);
    assert_eq!((count("order_batches").await, count("order_items").await), (1, 1));
}

#[laravel::test]
async fn auto_confirm_xac_nhan_ngay(app: Application) {
    let (token, item) = setup("os3", true).await;
    app.post(format!("/api/customer/sessions/{token}/orders"))
        .json(body("key-0000003", json!([{"item_id": item, "qty": 1}])))
        .await
        .assert_status(201)
        .assert_json_path("status", "confirmed");
    // KDS chỉ lấy món `cooking`: đơn tự xác nhận phải vào thẳng trạng thái này.
    let cooking =
        db::query!("SELECT COUNT(*) AS n FROM order_items WHERE status = 'cooking' AND cooking_at IS NOT NULL")
            .scalar::<i64>()
            .await
            .unwrap()
            .unwrap();
    assert_eq!(cooking, 1);
}

#[laravel::test]
async fn gioi_han_50_dong_va_99_phan(app: Application) {
    let (token, item) = setup("os4", false).await;
    let url = format!("/api/customer/sessions/{token}/orders");
    let many: Vec<Value> = (0..51).map(|_| json!({"item_id": item, "qty": 1})).collect();
    app.post(&url)
        .json(body("key-0000004", json!(many)))
        .await
        .assert_status(422);
    app.post(&url)
        .json(body("key-0000005", json!([{"item_id": item, "qty": 100}])))
        .await
        .assert_status(422);
    let fifty: Vec<Value> = (0..50).map(|_| json!({"item_id": item, "qty": 99})).collect();
    app.post(&url)
        .json(body("key-0000006", json!(fifty)))
        .await
        .assert_status(201);
    assert_eq!(count("order_items").await, 50);
}

#[laravel::test]
async fn loi_dong_thi_khong_tao_gi(app: Application) {
    let (token, item) = setup("os5", false).await;
    app.post(format!("/api/customer/sessions/{token}/orders"))
        .json(body(
            "key-0000007",
            json!([{"item_id": item, "qty": 1}, {"item_id": item, "qty": 1, "seen_price": 25000}]),
        ))
        .await
        .assert_status(422)
        .assert_json_path("errors.line_1.0", "price_changed:25000:30000");
    assert_eq!(count("order_batches").await, 0);
}

#[laravel::test]
async fn phien_dong_bi_tu_choi(app: Application) {
    let (token, item) = setup("os6", false).await;
    db::query!("UPDATE table_sessions SET status = 'closed', closed_at = NOW() WHERE token = {token}")
        .update()
        .await
        .unwrap();
    app.post(format!("/api/customer/sessions/{token}/orders"))
        .json(body("key-0000008", json!([{"item_id": item, "qty": 1}])))
        .await
        .assert_status(409)
        .assert_json_path("code", "session_closed");
}

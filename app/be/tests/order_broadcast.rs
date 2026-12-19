//! RT-04: lượt gọi mới chờ xác nhận phát sự kiện `order.batch.created` tới màn nhân viên chi nhánh.
use app::events::OrderBatchCreated;
use laravel::broadcast;
use laravel::db;
use laravel::testing::prelude::*;
use serde_json::{Value, json};

/// Dựng chi nhánh, danh mục, 1 món 30.000đ, bàn B1 và phiên mở; trả `(branch_id, token, item_id)`.
async fn setup(code: &str, auto_confirm: bool) -> (i64, String, i64) {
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
    (branch, token, item)
}

fn body(key: &str, lines: Value) -> Value {
    json!({"idempotency_key": key, "lines": lines})
}

#[laravel::test]
async fn tao_luot_cho_xac_nhan_phat_su_kien_dung_kenh_va_du_lieu(app: Application) {
    let (branch, token, item) = setup("ob1", false).await;
    let broadcasts = broadcast::fake();

    app.post(format!("/api/customer/sessions/{token}/orders"))
        .json(body(
            "key-0000001",
            json!([{"item_id": item, "qty": 2, "seen_price": 30000}]),
        ))
        .await
        .assert_status(201);

    let batch_id: i64 = db::query!("SELECT MAX(id) FROM order_batches")
        .scalar::<i64>()
        .await
        .unwrap()
        .unwrap();
    let session_id: i64 = db::query!("SELECT MAX(id) FROM table_sessions")
        .scalar::<i64>()
        .await
        .unwrap()
        .unwrap();
    broadcasts.assert_broadcasted_where::<OrderBatchCreated>(|event| {
        event.name == "order.batch.created"
            && event.channels == [format!("private-branch.{branch}.service")]
            && event.payload["batch_id"] == batch_id
            && event.payload["session_id"] == session_id
            && event.payload["table_name"] == "B1"
            && event.payload["source"] == "guest"
            && !event.queued
    });
}

#[laravel::test]
async fn gui_lai_trung_khoa_khong_phat_them(app: Application) {
    let (_branch, token, item) = setup("ob2", false).await;
    let broadcasts = broadcast::fake();
    let payload = body("key-0000002", json!([{"item_id": item, "qty": 1, "seen_price": 30000}]));

    app.post(format!("/api/customer/sessions/{token}/orders"))
        .json(payload.clone())
        .await
        .assert_status(201);
    app.post(format!("/api/customer/sessions/{token}/orders"))
        .json(payload)
        .await
        .assert_ok()
        .assert_json_path("replayed", true);

    broadcasts.assert_broadcasted_times::<OrderBatchCreated>(1);
}

#[laravel::test]
async fn chi_nhanh_tu_dong_xac_nhan_khong_phat(app: Application) {
    let (_branch, token, item) = setup("ob3", true).await;
    let broadcasts = broadcast::fake();

    app.post(format!("/api/customer/sessions/{token}/orders"))
        .json(body(
            "key-0000003",
            json!([{"item_id": item, "qty": 1, "seen_price": 30000}]),
        ))
        .await
        .assert_status(201)
        .assert_json_path("status", "confirmed");

    broadcasts.assert_not_broadcasted::<OrderBatchCreated>();
}

#[laravel::test]
async fn gui_loi_khong_phat(app: Application) {
    let (_branch, token, item) = setup("ob4", false).await;
    let broadcasts = broadcast::fake();

    app.post(format!("/api/customer/sessions/{token}/orders"))
        .json(body(
            "key-0000004",
            json!([{"item_id": item, "qty": 1, "seen_price": 1}]),
        ))
        .await
        .assert_status(422);

    broadcasts.assert_nothing_broadcasted();
}

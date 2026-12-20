//! E-11: `GET /api/customer/sessions/{token}/menu` — cache theo chi nhánh, xóa cache khi đổi.
use app::models::User;
use laravel::db;
use laravel::model::create;
use laravel::testing::TestResponse;
use laravel::testing::prelude::*;
use serde_json::{Value, json};

async fn scalar(sql_id: Option<i64>) -> i64 {
    sql_id.unwrap()
}

async fn branch(code: &str) -> i64 {
    db::query!("INSERT INTO branches (code, name) VALUES ({code}, {code})")
        .insert()
        .await
        .unwrap();
    scalar(
        db::query!("SELECT id FROM branches WHERE code = {code}")
            .scalar::<i64>()
            .await
            .unwrap(),
    )
    .await
}

async fn item(name: &str) -> i64 {
    db::query!(
        "INSERT INTO categories (name, name_key, sort, visible, created_at, updated_at) \
         VALUES ('Nước', 'nước', 1, 1, NOW(), NOW())"
    )
    .insert()
    .await
    .unwrap();
    let cat = scalar(
        db::query!("SELECT id FROM categories WHERE name_key = 'nước'")
            .scalar::<i64>()
            .await
            .unwrap(),
    )
    .await;
    let key = name.to_lowercase();
    db::query!(
        "INSERT INTO menu_items (category_id, name, name_key, price, station, status, sort, created_at, updated_at) \
         VALUES ({cat}, {name}, {key}, 30000, 'bar', 'on_sale', 1, NOW(), NOW())"
    )
    .insert()
    .await
    .unwrap();
    scalar(
        db::query!("SELECT id FROM menu_items WHERE name_key = {key}")
            .scalar::<i64>()
            .await
            .unwrap(),
    )
    .await
}

async fn session(branch_id: i64, token: &str) {
    db::query!(
        "INSERT INTO areas (branch_id, name, name_key, sort, created_at, updated_at) \
         VALUES ({branch_id}, 'A', 'a', 1, NOW(), NOW())"
    )
    .insert()
    .await
    .unwrap();
    let area = scalar(
        db::query!("SELECT id FROM areas WHERE branch_id = {branch_id}")
            .scalar::<i64>()
            .await
            .unwrap(),
    )
    .await;
    let qr = format!("qr-{token}");
    db::query!(
        "INSERT INTO tables (branch_id, area_id, name, name_key, seats, qr_token, active, created_at, updated_at) \
         VALUES ({branch_id}, {area}, 'B01', 'b01', 4, {qr}, 1, NOW(), NOW())"
    )
    .insert()
    .await
    .unwrap();
    let table = scalar(
        db::query!("SELECT id FROM tables WHERE qr_token = {qr}")
            .scalar::<i64>()
            .await
            .unwrap(),
    )
    .await;
    db::query!(
        "INSERT INTO table_sessions (branch_id, table_id, token, status, opened_at, created_at, updated_at) \
         VALUES ({branch_id}, {table}, {token}, 'open', NOW(), NOW(), NOW())"
    )
    .insert()
    .await
    .unwrap();
}

async fn owner(app: &Application) -> TestResponse {
    create!(User {
        name: "Chủ",
        email: "owner@sora.test",
        password: "secret-pass",
        role: "owner"
    })
    .await
    .unwrap();
    let response = app
        .post("/auth/login")
        .json(json!({"login": "owner@sora.test", "password": "secret-pass"}))
        .await;
    response.assert_ok();
    response
}

async fn price_of(app: &Application, token: &str) -> i64 {
    let body: Value = app.get(format!("/api/customer/sessions/{token}/menu")).await.json();
    body["categories"][0]["items"][0]["price"].as_i64().unwrap()
}

#[laravel::test]
async fn menu_duoc_cache_va_xoa_khi_doi_gia(app: Application) -> laravel::Result<()> {
    let a = branch("mc-a").await;
    let b = branch("mc-b").await;
    let it = item("Trà đào").await;
    session(a, "tok-a").await;
    session(b, "tok-b").await;
    let owner = owner(&app).await;

    assert_eq!(price_of(&app, "tok-a").await, 30000);

    // Sửa thẳng DB (không qua API) → còn đọc từ cache.
    db::query!("UPDATE menu_items SET price = 31000 WHERE id = {it}")
        .update()
        .await
        .unwrap();
    assert_eq!(price_of(&app, "tok-a").await, 30000);

    // Đổi giá ghi đè qua API → cache bị xóa, chi nhánh A thấy giá mới, B vẫn giá chung.
    app.put(format!("/branches/{a}/item-prices/{it}"))
        .with_cookies_from(&owner)
        .header("Accept", "application/json")
        .json(json!({"price": 35000}))
        .await
        .assert_ok();
    assert_eq!(price_of(&app, "tok-a").await, 35000);
    assert_eq!(price_of(&app, "tok-b").await, 31000);

    app.get("/api/customer/sessions/nope/menu").await.assert_status(404);
    Ok(())
}

#[laravel::test]
async fn menu_co_nhom_tuy_chon_va_het_theo_chi_nhanh(app: Application) -> laravel::Result<()> {
    let b = branch("tc").await;
    let it = item("Trà sữa").await;
    session(b, "tok-tc").await;
    db::query!("INSERT INTO option_groups (name, min_select, max_select, created_at, updated_at) VALUES ('Size', 1, 1, NOW(), NOW())")
        .insert()
        .await?;
    let g = db::query!("SELECT MAX(id) FROM option_groups")
        .scalar::<i64>()
        .await?
        .unwrap();
    db::query!(
        "INSERT INTO item_option_groups (item_id, group_id, created_at, updated_at) VALUES ({it}, {g}, NOW(), NOW())"
    )
    .insert()
    .await?;
    db::query!("INSERT INTO options (group_id, name, price_delta, sold_out, created_at, updated_at) VALUES ({g}, 'Lớn', 5000, 0, NOW(), NOW())")
        .insert()
        .await?;
    let opt = db::query!("SELECT MAX(id) FROM options")
        .scalar::<i64>()
        .await?
        .unwrap();
    db::query!("INSERT INTO branch_option_overrides (branch_id, option_id, sold_out, created_at, updated_at) VALUES ({b}, {opt}, 1, NOW(), NOW())")
        .insert()
        .await?;

    app.get("/api/customer/sessions/tok-tc/menu")
        .await
        .assert_ok()
        .assert_json_path("categories.0.items.0.option_groups.0.min_select", 1)
        .assert_json_path("categories.0.items.0.option_groups.0.options.0.price_delta", 5000)
        .assert_json_path("categories.0.items.0.option_groups.0.options.0.sold_out", true);

    Ok(())
}

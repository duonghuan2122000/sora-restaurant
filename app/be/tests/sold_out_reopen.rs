//! E-05: trạng thái Tạm hết của món theo chi nhánh (`/branches/{branch}/sold-out`).
use app::console::reopen_sold_out;
use app::models::User;
use laravel::db;
use laravel::model::create;
use laravel::testing::TestResponse;
use laravel::testing::prelude::*;
use serde_json::json;

async fn branch(code: &str) -> i64 {
    db::query!("INSERT INTO branches (code, name) VALUES ({code}, {code})")
        .insert()
        .await
        .unwrap();
    db::query!("SELECT id FROM branches WHERE code = {code}")
        .scalar::<i64>()
        .await
        .unwrap()
        .unwrap()
}

async fn shared_item(name: &str) -> i64 {
    db::query!("INSERT INTO categories (name, name_key, sort, visible, created_at, updated_at) VALUES ('Nước', 'nước', 1, 1, NOW(), NOW())")
        .insert()
        .await
        .ok();
    let cat: i64 = db::query!("SELECT id FROM categories WHERE name_key = 'nước' AND branch_id IS NULL")
        .scalar::<i64>()
        .await
        .unwrap()
        .unwrap();
    let key = name.to_lowercase();
    db::query!(
        "INSERT INTO menu_items (category_id, name, name_key, price, station, status, sort, created_at, updated_at) \
         VALUES ({cat}, {name}, {key}, 30000, 'bar', 'on_sale', 1, NOW(), NOW())"
    )
    .insert()
    .await
    .unwrap();
    db::query!("SELECT id FROM menu_items WHERE name_key = {key}")
        .scalar::<i64>()
        .await
        .unwrap()
        .unwrap()
}

async fn login_as(app: &Application, role: &str, branches: &[i64]) -> TestResponse {
    let email = format!("{role}@sora.test");
    create!(User {
        name: "Người thử",
        email: email.clone(),
        password: "secret-pass",
        role: role
    })
    .await
    .unwrap();
    let user_id: i64 = db::query!("SELECT id FROM users WHERE email = {email}")
        .scalar::<i64>()
        .await
        .unwrap()
        .unwrap();
    for b in branches {
        db::query!("INSERT INTO user_branches (user_id, branch_id) VALUES ({user_id}, {b})")
            .insert()
            .await
            .unwrap();
    }
    let response = app
        .post("/auth/login")
        .json(json!({"login": email, "password": "secret-pass"}))
        .await;
    response.assert_ok();
    response
}

async fn put_sold_out(app: &Application, s: &TestResponse, b: i64, item: i64, body: serde_json::Value) {
    app.put(format!("/branches/{b}/sold-out/{item}"))
        .with_cookies_from(s)
        .header("Accept", "application/json")
        .json(body)
        .await
        .assert_ok();
}

#[laravel::test]
async fn job_chi_mo_ban_lai_mon_co_co_tu_mo(app: Application) -> laravel::Result<()> {
    let b = branch("ro-q1").await;
    let auto = shared_item("Cà phê").await;
    let manual = shared_item("Bánh flan").await;
    let staff = login_as(&app, "staff", &[b]).await;
    put_sold_out(
        &app,
        &staff,
        b,
        auto,
        json!({"sold_out": true, "reopen_next_day": true}),
    )
    .await;
    put_sold_out(&app, &staff, b, manual, json!({"sold_out": true})).await;

    reopen_sold_out().await?;

    let out = db::query!("SELECT item_id FROM branch_item_overrides WHERE branch_id = {b} AND sold_out = 1")
        .scalar::<i64>()
        .await?;
    assert_eq!(out, Some(manual));
    Ok(())
}

#[laravel::test]
async fn mo_ban_lai_thu_cong_xoa_co(app: Application) -> laravel::Result<()> {
    let b = branch("ro-q2").await;
    let item = shared_item("Sữa chua").await;
    let staff = login_as(&app, "staff", &[b]).await;
    put_sold_out(
        &app,
        &staff,
        b,
        item,
        json!({"sold_out": true, "reopen_next_day": true}),
    )
    .await;
    put_sold_out(
        &app,
        &staff,
        b,
        item,
        json!({"sold_out": false, "reopen_next_day": true}),
    )
    .await;
    let flag = db::query!("SELECT reopen_next_day FROM branch_item_overrides WHERE branch_id = {b}")
        .scalar::<bool>()
        .await?;
    assert_eq!(flag, Some(false));
    Ok(())
}

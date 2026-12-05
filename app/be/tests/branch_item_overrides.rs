//! E-01: bật/tắt bán món của menu chung tại chi nhánh (`/branches/{branch}/item-overrides`).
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

async fn set_sale(
    app: &Application,
    s: &TestResponse,
    branch: i64,
    item: i64,
    body: serde_json::Value,
) -> TestResponse {
    app.put(format!("/branches/{branch}/item-overrides/{item}"))
        .with_cookies_from(s)
        .header("Accept", "application/json")
        .json(body)
        .await
}

#[laravel::test]
async fn owner_tat_ban_mon_tai_chi_nhanh_va_bat_lai(app: Application) -> laravel::Result<()> {
    let q1 = branch("ov-q1").await;
    let item = shared_item("Trà đá").await;
    let owner = login_as(&app, "owner", &[]).await;

    let off = set_sale(&app, &owner, q1, item, json!({"enabled": false})).await;
    off.assert_ok()
        .assert_json_path("enabled", false)
        .assert_json_path("item_id", item);

    let on = set_sale(&app, &owner, q1, item, json!({"enabled": true})).await;
    on.assert_ok().assert_json_path("enabled", true);

    let list = app
        .get(format!("/branches/{q1}/item-overrides"))
        .with_cookies_from(&owner)
        .header("Accept", "application/json")
        .await;
    list.assert_ok();
    assert_eq!(list.json().as_array().unwrap().len(), 1);
    Ok(())
}

#[laravel::test]
async fn manager_chi_chinh_chi_nhanh_minh(app: Application) -> laravel::Result<()> {
    let mine = branch("ov-mine").await;
    let other = branch("ov-other").await;
    let item = shared_item("Bia").await;
    let manager = login_as(&app, "manager", &[mine]).await;

    set_sale(&app, &manager, mine, item, json!({"enabled": false}))
        .await
        .assert_ok();
    set_sale(&app, &manager, other, item, json!({"enabled": false}))
        .await
        .assert_status(403);
    Ok(())
}

#[laravel::test]
async fn tu_choi_gia_tri_sai_va_mon_khong_ton_tai(app: Application) -> laravel::Result<()> {
    let q1 = branch("ov-validate").await;
    let item = shared_item("Nước cam").await;
    let owner = login_as(&app, "owner", &[]).await;

    set_sale(&app, &owner, q1, item, json!({"enabled": "no"}))
        .await
        .assert_status(422);
    set_sale(&app, &owner, q1, 999_999, json!({"enabled": false}))
        .await
        .assert_status(404);
    Ok(())
}

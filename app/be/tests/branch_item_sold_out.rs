//! E-05: trạng thái Tạm hết của món theo chi nhánh (`/branches/{branch}/sold-out`).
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

async fn set_sold_out(
    app: &Application,
    s: &TestResponse,
    branch: i64,
    item: i64,
    body: serde_json::Value,
) -> TestResponse {
    app.put(format!("/branches/{branch}/sold-out/{item}"))
        .with_cookies_from(s)
        .header("Accept", "application/json")
        .json(body)
        .await
}

async fn list(app: &Application, s: &TestResponse, branch: i64) -> TestResponse {
    app.get(format!("/branches/{branch}/sold-out"))
        .with_cookies_from(s)
        .header("Accept", "application/json")
        .await
}

#[laravel::test]
async fn staff_bao_het_mon_roi_mo_ban_lai(app: Application) -> laravel::Result<()> {
    let q1 = branch("so-q1").await;
    let item = shared_item("Trà đá").await;
    let staff = login_as(&app, "staff", &[q1]).await;

    set_sold_out(&app, &staff, q1, item, json!({"sold_out": true}))
        .await
        .assert_ok()
        .assert_json_path("sold_out", true);
    assert_eq!(list(&app, &staff, q1).await.json().as_array().unwrap().len(), 1);

    set_sold_out(&app, &staff, q1, item, json!({"sold_out": false}))
        .await
        .assert_ok()
        .assert_json_path("sold_out", false);
    assert!(list(&app, &staff, q1).await.json().as_array().unwrap().is_empty());
    Ok(())
}

#[laravel::test]
async fn kitchen_duoc_goi_nhung_chi_chi_nhanh_minh(app: Application) -> laravel::Result<()> {
    let mine = branch("so-mine").await;
    let other = branch("so-other").await;
    let item = shared_item("Bia").await;
    let kitchen = login_as(&app, "kitchen", &[mine]).await;

    set_sold_out(&app, &kitchen, mine, item, json!({"sold_out": true}))
        .await
        .assert_ok();
    set_sold_out(&app, &kitchen, other, item, json!({"sold_out": true}))
        .await
        .assert_status(403);
    Ok(())
}

#[laravel::test]
async fn tach_rieng_theo_chi_nhanh_va_khong_dung_den_enabled(app: Application) -> laravel::Result<()> {
    let a = branch("so-a").await;
    let b = branch("so-b").await;
    let item = shared_item("Nước cam").await;
    let owner = login_as(&app, "owner", &[]).await;

    set_sold_out(&app, &owner, a, item, json!({"sold_out": true}))
        .await
        .assert_ok();
    assert!(list(&app, &owner, b).await.json().as_array().unwrap().is_empty());
    let enabled = db::query!("SELECT enabled FROM branch_item_overrides WHERE branch_id = {a} AND item_id = {item}")
        .scalar::<bool>()
        .await
        .unwrap()
        .unwrap();
    assert!(enabled);
    Ok(())
}

#[laravel::test]
async fn tu_choi_gia_tri_sai_va_mon_khong_ton_tai(app: Application) -> laravel::Result<()> {
    let q1 = branch("so-validate").await;
    let item = shared_item("Chanh").await;
    let owner = login_as(&app, "owner", &[]).await;

    set_sold_out(&app, &owner, q1, item, json!({"sold_out": "yes"}))
        .await
        .assert_status(422);
    set_sold_out(&app, &owner, q1, 999_999, json!({"sold_out": true}))
        .await
        .assert_status(404);
    Ok(())
}

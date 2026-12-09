//! E-03: giá riêng + Trở về giá chung (`/branches/{branch}/item-prices`).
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

async fn put_price(
    app: &Application,
    s: &TestResponse,
    branch: i64,
    item: i64,
    body: serde_json::Value,
) -> TestResponse {
    app.put(format!("/branches/{branch}/item-prices/{item}"))
        .with_cookies_from(s)
        .header("Accept", "application/json")
        .json(body)
        .await
}

async fn reset(app: &Application, s: &TestResponse, branch: i64, item: i64) -> TestResponse {
    app.delete(format!("/branches/{branch}/item-prices/{item}"))
        .with_cookies_from(s)
        .header("Accept", "application/json")
        .await
}

async fn list(app: &Application, s: &TestResponse, branch: i64) -> TestResponse {
    app.get(format!("/branches/{branch}/item-prices"))
        .with_cookies_from(s)
        .header("Accept", "application/json")
        .await
}

#[laravel::test]
async fn dat_gia_rieng_roi_tro_ve_gia_chung(app: Application) -> laravel::Result<()> {
    let a = branch("pr-a").await;
    let b = branch("pr-b").await;
    let item = shared_item("Trà đào").await;
    let owner = login_as(&app, "owner", &[]).await;

    put_price(&app, &owner, a, item, json!({"price": 35000}))
        .await
        .assert_ok()
        .assert_json_path("price", 35000)
        .assert_json_path("base_price", 30000);
    assert_eq!(list(&app, &owner, a).await.json().as_array().unwrap().len(), 1);
    assert!(list(&app, &owner, b).await.json().as_array().unwrap().is_empty());

    reset(&app, &owner, a, item).await.assert_ok();
    assert!(list(&app, &owner, a).await.json().as_array().unwrap().is_empty());
    let logs = db::query!("SELECT COUNT(*) FROM audit_logs WHERE action = 'branch_item.price'")
        .scalar::<i64>()
        .await?
        .unwrap_or(0);
    assert_eq!(logs, 2);
    Ok(())
}

#[laravel::test]
async fn hai_request_dong_thoi_cung_branch_item_khong_loi_500(app: Application) -> laravel::Result<()> {
    let b = branch("pr-race").await;
    let item = shared_item("Sữa tươi").await;
    let owner = login_as(&app, "owner", &[]).await;

    let (r1, r2) = tokio::join!(
        put_price(&app, &owner, b, item, json!({"price": 20000})),
        put_price(&app, &owner, b, item, json!({"price": 25000})),
    );
    r1.assert_ok();
    r2.assert_ok();

    let rows: i64 = db::query!("SELECT COUNT(*) FROM branch_item_overrides WHERE branch_id = {b} AND item_id = {item}")
        .scalar::<i64>()
        .await?
        .unwrap_or(0);
    assert_eq!(rows, 1);

    let price: i64 = db::query!("SELECT price FROM branch_item_overrides WHERE branch_id = {b} AND item_id = {item}")
        .scalar::<i64>()
        .await?
        .unwrap();
    assert!(price == 20000 || price == 25000);
    Ok(())
}

#[laravel::test]
async fn hai_request_tro_ve_gia_chung_dong_thoi_chi_ghi_mot_audit(app: Application) -> laravel::Result<()> {
    let b = branch("pr-race-reset").await;
    let item = shared_item("Nước cam").await;
    let owner = login_as(&app, "owner", &[]).await;
    put_price(&app, &owner, b, item, json!({"price": 20000}))
        .await
        .assert_ok();

    let (r1, r2) = tokio::join!(reset(&app, &owner, b, item), reset(&app, &owner, b, item));
    r1.assert_ok();
    r2.assert_ok();

    let logs = db::query!("SELECT COUNT(*) FROM audit_logs WHERE action = 'branch_item.price'")
        .scalar::<i64>()
        .await?
        .unwrap_or(0);
    assert_eq!(logs, 2); // 1 lần đặt + 1 lần trở về
    Ok(())
}

#[laravel::test]
async fn manager_chi_chi_nhanh_minh_va_staff_bi_chan(app: Application) -> laravel::Result<()> {
    let mine = branch("pr-mine").await;
    let other = branch("pr-other").await;
    let item = shared_item("Cà phê").await;
    let manager = login_as(&app, "manager", &[mine]).await;
    put_price(&app, &manager, mine, item, json!({"price": 40000}))
        .await
        .assert_ok();
    put_price(&app, &manager, other, item, json!({"price": 40000}))
        .await
        .assert_status(403);
    reset(&app, &manager, other, item).await.assert_status(403);

    let staff = login_as(&app, "staff", &[mine]).await;
    put_price(&app, &staff, mine, item, json!({"price": 40000}))
        .await
        .assert_status(403);
    Ok(())
}

#[laravel::test]
async fn tu_choi_gia_sai_va_mon_khong_ton_tai(app: Application) -> laravel::Result<()> {
    let q1 = branch("pr-validate").await;
    let item = shared_item("Chanh").await;
    let owner = login_as(&app, "owner", &[]).await;

    put_price(&app, &owner, q1, item, json!({"price": -1}))
        .await
        .assert_status(422);
    put_price(&app, &owner, q1, item, json!({"price": "abc"}))
        .await
        .assert_status(422);
    put_price(&app, &owner, q1, 999_999, json!({"price": 1000}))
        .await
        .assert_status(404);
    Ok(())
}

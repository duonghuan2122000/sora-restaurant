//! Q-03: đổi giá chung kèm chi nhánh giữ giá riêng (BR-13).
use app::models::User;
use laravel::db;
use laravel::model::create;
use laravel::testing::TestResponse;
use laravel::testing::prelude::*;
use serde_json::json;

async fn login_owner(app: &Application) -> laravel::Result<TestResponse> {
    create!(User {
        name: "Người thử",
        email: "owner@sora.test",
        password: "secret-pass",
        role: "owner"
    })
    .await?;
    let response = app
        .post("/auth/login")
        .json(json!({"login": "owner@sora.test", "password": "secret-pass"}))
        .await;
    response.assert_ok();
    Ok(response)
}

async fn category(app: &Application, owner: &TestResponse, name: &str) -> i64 {
    let res = app
        .post("/menu/categories")
        .with_cookies_from(owner)
        .header("Accept", "application/json")
        .json(json!({"name": name}))
        .await;
    res.assert_status(201);
    res.json()["id"].as_i64().unwrap()
}

async fn new_item(app: &Application, owner: &TestResponse, cat: i64, name: &str, price: i64) -> i64 {
    let res = app
        .post("/menu/items")
        .with_cookies_from(owner)
        .header("Accept", "application/json")
        .json(json!({"category_id": cat, "name": name, "price": price, "station": "bar"}))
        .await;
    res.assert_status(201);
    res.json()["id"].as_i64().unwrap()
}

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

async fn set_override(app: &Application, owner: &TestResponse, b: i64, item: i64, price: i64) {
    app.put(format!("/branches/{b}/item-prices/{item}"))
        .with_cookies_from(owner)
        .header("Accept", "application/json")
        .json(json!({"price": price}))
        .await
        .assert_ok();
}

async fn base_put(app: &Application, owner: &TestResponse, item: i64, body: serde_json::Value) -> TestResponse {
    app.put(format!("/menu/items/{item}/base-price"))
        .with_cookies_from(owner)
        .header("Accept", "application/json")
        .json(body)
        .await
}

async fn history(item: i64, branch_id: Option<i64>) -> i64 {
    db::query!("SELECT COUNT(*) FROM price_history WHERE item_id = {item} AND branch_id <=> {branch_id}")
        .scalar::<i64>()
        .await
        .unwrap()
        .unwrap_or(0)
}

#[laravel::test]
async fn giu_gia_rieng_mac_dinh(app: Application) -> laravel::Result<()> {
    let owner = login_owner(&app).await?;
    let cat = category(&app, &owner, "A").await;
    let item = new_item(&app, &owner, cat, "Phở", 50000).await;
    let b = branch("bp-q1").await;
    set_override(&app, &owner, b, item, 60000).await;

    let list = app
        .get(format!("/menu/items/{item}/price-overrides"))
        .with_cookies_from(&owner)
        .header("Accept", "application/json")
        .await;
    list.assert_ok();
    assert_eq!(list.json()[0]["branch_id"].as_i64(), Some(b));
    assert_eq!(list.json()[0]["price"].as_i64(), Some(60000));

    let res = base_put(&app, &owner, item, json!({"price": 55000})).await;
    res.assert_ok();
    assert_eq!(res.json()["item"]["price"].as_i64(), Some(55000));
    assert_eq!(res.json()["kept_branches"].as_array().unwrap().len(), 1);
    assert!(res.json()["overridden_branches"].as_array().unwrap().is_empty());
    let kept = db::query!("SELECT price FROM branch_item_overrides WHERE branch_id = {b} AND item_id = {item}")
        .scalar::<i64>()
        .await?;
    assert_eq!(kept, Some(60000));
    assert_eq!(history(item, None).await, 1);
    Ok(())
}

#[laravel::test]
async fn de_len_gia_rieng_khi_chon(app: Application) -> laravel::Result<()> {
    let owner = login_owner(&app).await?;
    let cat = category(&app, &owner, "A").await;
    let item = new_item(&app, &owner, cat, "Phở", 50000).await;
    let b = branch("bp-q2").await;
    set_override(&app, &owner, b, item, 60000).await;

    let res = base_put(&app, &owner, item, json!({"price": 55000, "override_branches": true})).await;
    res.assert_ok();
    assert!(res.json()["kept_branches"].as_array().unwrap().is_empty());
    assert_eq!(res.json()["overridden_branches"][0]["branch_id"].as_i64(), Some(b));
    let left = db::query!(
        "SELECT COUNT(*) FROM branch_item_overrides WHERE branch_id = {b} AND item_id = {item} AND price IS NOT NULL"
    )
    .scalar::<i64>()
    .await?;
    assert_eq!(left, Some(0));
    // Giá chung + giá riêng đặt lúc đầu (1) + bị đè (1).
    assert_eq!(history(item, None).await, 1);
    assert_eq!(history(item, Some(b)).await, 2);
    Ok(())
}

#[laravel::test]
async fn gia_sai_hoac_mon_khong_co(app: Application) -> laravel::Result<()> {
    let owner = login_owner(&app).await?;
    let cat = category(&app, &owner, "A").await;
    let item = new_item(&app, &owner, cat, "Phở", 50000).await;
    base_put(&app, &owner, item, json!({"price": -1}))
        .await
        .assert_status(422);
    base_put(&app, &owner, item, json!({})).await.assert_status(422);
    base_put(&app, &owner, 999_999, json!({"price": 1000}))
        .await
        .assert_status(404);
    Ok(())
}

#[laravel::test]
async fn khong_dang_nhap_bi_chan(app: Application) -> laravel::Result<()> {
    let res = app
        .put("/menu/items/1/base-price")
        .header("Accept", "application/json")
        .json(json!({"price": 1000}))
        .await;
    assert!([401, 403, 419].contains(&res.status().as_u16()));
    Ok(())
}

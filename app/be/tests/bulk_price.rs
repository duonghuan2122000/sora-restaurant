//! Q-05: sửa giá hàng loạt + xem trước.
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

async fn bulk(app: &Application, owner: &TestResponse, body: serde_json::Value) -> TestResponse {
    app.post("/menu/items/bulk-price")
        .with_cookies_from(owner)
        .header("Accept", "application/json")
        .json(body)
        .await
}

async fn price_of(item: i64) -> i64 {
    db::query!("SELECT price FROM menu_items WHERE id = {item}")
        .scalar::<i64>()
        .await
        .unwrap()
        .unwrap()
}

#[laravel::test]
async fn xem_truoc_khong_ghi_roi_ap_dung(app: Application) -> laravel::Result<()> {
    let owner = login_owner(&app).await?;
    let c1 = category(&app, &owner, "A").await;
    let c2 = category(&app, &owner, "B").await;
    let a = new_item(&app, &owner, c1, "Phở", 50000).await;
    let b = new_item(&app, &owner, c2, "Bún", 45000).await;
    let br = branch("bulk-q1").await;
    set_override(&app, &owner, br, a, 60000).await;

    let pre = bulk(
        &app,
        &owner,
        json!({"mode":"percent","value":10,"scope":"category","category_id":c1}),
    )
    .await;
    pre.assert_ok();
    assert_eq!(pre.json()["applied"], false);
    assert_eq!(pre.json()["changes"].as_array().unwrap().len(), 1);
    assert_eq!(pre.json()["changes"][0]["new_price"].as_i64(), Some(55000));
    assert_eq!(pre.json()["changes"][0]["kept_branches"].as_i64(), Some(1));
    assert_eq!(price_of(a).await, 50000);

    let res = bulk(
        &app,
        &owner,
        json!({"mode":"percent","value":10,"scope":"all","apply":true}),
    )
    .await;
    res.assert_ok();
    assert_eq!(price_of(a).await, 55000);
    assert_eq!(price_of(b).await, 50000); // 49.500 làm tròn nửa lên
    let kept = db::query!("SELECT price FROM branch_item_overrides WHERE branch_id = {br} AND item_id = {a}")
        .scalar::<i64>()
        .await?;
    assert_eq!(kept, Some(60000));
    let hist = db::query!("SELECT COUNT(*) FROM price_history WHERE item_id = {b} AND branch_id IS NULL")
        .scalar::<i64>()
        .await?;
    assert_eq!(hist, Some(1));
    Ok(())
}

#[laravel::test]
async fn so_tien_theo_mon_va_bo_qua_gia_goc(app: Application) -> laravel::Result<()> {
    let owner = login_owner(&app).await?;
    let c = category(&app, &owner, "A").await;
    let a = new_item(&app, &owner, c, "Phở", 50000).await;
    let b = new_item(&app, &owner, c, "Bún", 3000).await;
    let res = bulk(
        &app,
        &owner,
        json!({"mode":"amount","value":-5000,"scope":"items","item_ids":[a,b],"apply":true}),
    )
    .await;
    res.assert_ok();
    assert_eq!(price_of(a).await, 45000);
    assert_eq!(price_of(b).await, 3000);
    assert_eq!(res.json()["skipped"][0]["item_id"].as_i64(), Some(b));
    Ok(())
}

#[laravel::test]
async fn dau_vao_sai_va_chua_dang_nhap(app: Application) -> laravel::Result<()> {
    let res = app
        .post("/menu/items/bulk-price")
        .header("Accept", "application/json")
        .json(json!({"mode":"percent","value":1,"scope":"all"}))
        .await;
    assert!([401, 403, 419].contains(&res.status().as_u16()));
    let owner = login_owner(&app).await?;
    bulk(&app, &owner, json!({"mode":"x","value":1,"scope":"all"}))
        .await
        .assert_status(422);
    bulk(&app, &owner, json!({"mode":"percent","scope":"all"}))
        .await
        .assert_status(422);
    bulk(&app, &owner, json!({"mode":"percent","value":1,"scope":"items"}))
        .await
        .assert_status(422);
    bulk(&app, &owner, json!({"mode":"amount","value":1.5,"scope":"all"}))
        .await
        .assert_status(422);
    Ok(())
}

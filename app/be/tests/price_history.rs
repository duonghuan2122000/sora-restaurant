//! Q-01: ghi `price_history` khi đổi giá chung (C-04) và giá riêng chi nhánh (E-03).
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

async fn count_history(item: i64, branch_id: Option<i64>) -> laravel::Result<i64> {
    Ok(
        db::query!("SELECT COUNT(*) FROM price_history WHERE item_id = {item} AND branch_id <=> {branch_id}")
            .scalar::<i64>()
            .await?
            .unwrap_or(0),
    )
}

#[laravel::test]
async fn tao_mon_moi_khong_ghi_lich_su(app: Application) -> laravel::Result<()> {
    let owner = login_owner(&app).await?;
    let cat = category(&app, &owner, "A").await;
    let item = new_item(&app, &owner, cat, "Phở", 50000).await;
    assert_eq!(count_history(item, None).await?, 0);
    Ok(())
}

#[laravel::test]
async fn doi_gia_chung_ghi_lich_su_khong_doi_khong_ghi(app: Application) -> laravel::Result<()> {
    let owner = login_owner(&app).await?;
    let cat = category(&app, &owner, "A").await;
    let item = new_item(&app, &owner, cat, "Phở", 50000).await;

    app.put(format!("/menu/items/{item}"))
        .with_cookies_from(&owner)
        .header("Accept", "application/json")
        .json(json!({"price": 55000}))
        .await
        .assert_ok();
    assert_eq!(count_history(item, None).await?, 1);
    let row = db::query!("SELECT old_price, new_price FROM price_history WHERE item_id = {item} AND branch_id IS NULL")
        .select_one()
        .await?
        .unwrap();
    assert_eq!(row.try_get::<i64>("old_price")?, 50000);
    assert_eq!(row.try_get::<i64>("new_price")?, 55000);

    // Gửi lại đúng giá hiện tại (kèm field khác) không tạo thêm bản ghi.
    app.put(format!("/menu/items/{item}"))
        .with_cookies_from(&owner)
        .header("Accept", "application/json")
        .json(json!({"price": 55000, "station": "kitchen"}))
        .await
        .assert_ok();
    assert_eq!(count_history(item, None).await?, 1);
    Ok(())
}

#[laravel::test]
async fn gia_rieng_chi_nhanh_dat_moi_doi_va_tro_ve_gia_chung(app: Application) -> laravel::Result<()> {
    let owner = login_owner(&app).await?;
    let cat = category(&app, &owner, "A").await;
    let item = new_item(&app, &owner, cat, "Trà đào", 30000).await;
    let b = branch("ph-q1").await;

    // Đặt giá riêng lần đầu: giá cũ coi là giá chung hiện tại.
    app.put(format!("/branches/{b}/item-prices/{item}"))
        .with_cookies_from(&owner)
        .header("Accept", "application/json")
        .json(json!({"price": 35000}))
        .await
        .assert_ok();
    assert_eq!(count_history(item, Some(b)).await?, 1);
    let row = db::query!("SELECT old_price, new_price FROM price_history WHERE item_id = {item} AND branch_id = {b}")
        .select_one()
        .await?
        .unwrap();
    assert_eq!(row.try_get::<i64>("old_price")?, 30000);
    assert_eq!(row.try_get::<i64>("new_price")?, 35000);

    // Đổi giá riêng lần 2.
    app.put(format!("/branches/{b}/item-prices/{item}"))
        .with_cookies_from(&owner)
        .header("Accept", "application/json")
        .json(json!({"price": 38000}))
        .await
        .assert_ok();
    assert_eq!(count_history(item, Some(b)).await?, 2);

    // Trở về giá chung: ghi thêm 1 bản ghi (giá riêng cũ → giá chung).
    app.delete(format!("/branches/{b}/item-prices/{item}"))
        .with_cookies_from(&owner)
        .header("Accept", "application/json")
        .await
        .assert_ok();
    assert_eq!(count_history(item, Some(b)).await?, 3);
    Ok(())
}

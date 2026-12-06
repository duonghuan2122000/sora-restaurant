//! C-13 (danh mục): sắp xếp lại toàn bộ danh mục chung.
use app::models::User;
use laravel::model::create;
use laravel::testing::TestResponse;
use laravel::testing::prelude::*;
use serde_json::json;

async fn login_owner(app: &Application) -> TestResponse {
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

#[laravel::test]
async fn sap_xep_lai_danh_muc(app: Application) -> laravel::Result<()> {
    let owner = login_owner(&app).await;
    let a = category(&app, &owner, "Nước").await;
    let b = category(&app, &owner, "Cơm").await;

    let res = app
        .post("/menu/categories/reorder")
        .with_cookies_from(&owner)
        .header("Accept", "application/json")
        .json(json!({"ids": [b, a]}))
        .await;
    res.assert_ok();
    let order: Vec<i64> = res
        .json()
        .as_array()
        .unwrap()
        .iter()
        .map(|v| v["id"].as_i64().unwrap())
        .collect();
    assert_eq!(order, vec![b, a]);

    app.post("/menu/categories/reorder")
        .with_cookies_from(&owner)
        .header("Accept", "application/json")
        .json(json!({"ids": [a, a]}))
        .await
        .assert_status(422);
    app.post("/menu/categories/reorder")
        .with_cookies_from(&owner)
        .header("Accept", "application/json")
        .json(json!({"ids": [a]}))
        .await
        .assert_status(422);
    Ok(())
}

//! C-11: gắn/bỏ/sắp nhóm tùy chọn vào món (`/menu/items/{id}/option-groups`), chỉ Owner.
use app::models::User;
use laravel::model::create;
use laravel::testing::TestResponse;
use laravel::testing::prelude::*;
use serde_json::{Value, json};

async fn login_as(app: &Application, role: &str) -> laravel::Result<TestResponse> {
    let email = format!("{role}@sora.test");
    create!(User {
        name: "Người thử",
        email: email.clone(),
        password: "secret-pass",
        role: role
    })
    .await?;
    let response = app
        .post("/auth/login")
        .json(json!({"login": email, "password": "secret-pass"}))
        .await;
    response.assert_ok();
    Ok(response)
}

async fn post(app: &Application, owner: &TestResponse, url: String, body: Value) -> TestResponse {
    app.post(url)
        .with_cookies_from(owner)
        .header("Accept", "application/json")
        .json(body)
        .await
}

async fn delete(app: &Application, owner: &TestResponse, url: String) -> TestResponse {
    app.delete(url)
        .with_cookies_from(owner)
        .header("Accept", "application/json")
        .await
}

async fn make_id(app: &Application, owner: &TestResponse, url: &str, body: Value) -> i64 {
    let res = post(app, owner, url.to_owned(), body).await;
    res.assert_status(201);
    res.json()["id"].as_i64().unwrap()
}

async fn make_item(app: &Application, owner: &TestResponse) -> i64 {
    let cat = make_id(app, owner, "/menu/categories", json!({"name": "Đồ uống"})).await;
    make_id(
        app,
        owner,
        "/menu/items",
        json!({"category_id": cat, "name": "Trà sữa", "price": 40000, "station": "bar"}),
    )
    .await
}

async fn make_group(app: &Application, owner: &TestResponse, name: &str) -> i64 {
    make_id(
        app,
        owner,
        "/menu/option-groups",
        json!({"name": name, "min_select": 0, "max_select": 2}),
    )
    .await
}

async fn list(app: &Application, owner: &TestResponse, item: i64) -> Vec<i64> {
    let res = app
        .get(format!("/menu/items/{item}/option-groups"))
        .with_cookies_from(owner)
        .header("Accept", "application/json")
        .await;
    res.assert_ok();
    res.json()
        .as_array()
        .unwrap()
        .iter()
        .map(|g| g["id"].as_i64().unwrap())
        .collect()
}

#[laravel::test]
async fn gan_bo_va_sap_nhom(app: Application) -> laravel::Result<()> {
    let owner = login_as(&app, "owner").await?;
    let item = make_item(&app, &owner).await;
    let a = make_group(&app, &owner, "Size").await;
    let b = make_group(&app, &owner, "Topping").await;
    assert!(list(&app, &owner, item).await.is_empty());

    let url = format!("/menu/items/{item}/option-groups");
    post(&app, &owner, url.clone(), json!({"group_id": a}))
        .await
        .assert_status(201);
    post(&app, &owner, url.clone(), json!({"group_id": b}))
        .await
        .assert_status(201);
    assert_eq!(list(&app, &owner, item).await, vec![a, b]);

    post(&app, &owner, format!("{url}/reorder"), json!({"ids": [b, a]}))
        .await
        .assert_ok();
    assert_eq!(list(&app, &owner, item).await, vec![b, a]);

    delete(&app, &owner, format!("{url}/{b}")).await.assert_status(204);
    assert_eq!(list(&app, &owner, item).await, vec![a]);
    Ok(())
}

#[laravel::test]
async fn validate_trung_thieu_va_khong_ton_tai(app: Application) -> laravel::Result<()> {
    let owner = login_as(&app, "owner").await?;
    let item = make_item(&app, &owner).await;
    let a = make_group(&app, &owner, "Size").await;
    let url = format!("/menu/items/{item}/option-groups");

    post(&app, &owner, url.clone(), json!({"group_id": a}))
        .await
        .assert_status(201);
    post(&app, &owner, url.clone(), json!({"group_id": a}))
        .await
        .assert_status(409);
    post(&app, &owner, url.clone(), json!({})).await.assert_status(422);
    post(&app, &owner, url.clone(), json!({"group_id": 999999}))
        .await
        .assert_status(404);
    post(
        &app,
        &owner,
        "/menu/items/999999/option-groups".into(),
        json!({"group_id": a}),
    )
    .await
    .assert_status(404);
    post(&app, &owner, format!("{url}/reorder"), json!({"ids": []}))
        .await
        .assert_status(422);
    let b = make_group(&app, &owner, "Topping").await;
    delete(&app, &owner, format!("{url}/{b}")).await.assert_status(404);
    Ok(())
}

#[laravel::test]
async fn nhom_da_xoa_mem_khong_con_trong_mon(app: Application) -> laravel::Result<()> {
    let owner = login_as(&app, "owner").await?;
    let item = make_item(&app, &owner).await;
    let a = make_group(&app, &owner, "Size").await;
    post(
        &app,
        &owner,
        format!("/menu/items/{item}/option-groups"),
        json!({"group_id": a}),
    )
    .await
    .assert_status(201);
    delete(&app, &owner, format!("/menu/option-groups/{a}"))
        .await
        .assert_status(204);
    assert!(list(&app, &owner, item).await.is_empty());
    Ok(())
}

#[laravel::test]
async fn chi_owner_duoc_dung(app: Application) -> laravel::Result<()> {
    let owner = login_as(&app, "owner").await?;
    let item = make_item(&app, &owner).await;
    let url = format!("/menu/items/{item}/option-groups");
    app.get(&url)
        .header("Accept", "application/json")
        .await
        .assert_status(401);
    let manager = login_as(&app, "manager").await?;
    app.get(&url)
        .with_cookies_from(&manager)
        .header("Accept", "application/json")
        .await
        .assert_status(403);
    Ok(())
}

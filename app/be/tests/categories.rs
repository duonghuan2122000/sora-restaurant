//! C-01: API danh mục menu chung (`/menu/categories`): ghi chỉ Owner, Manager được đọc.
use app::models::User;
use laravel::db;
use laravel::model::create;
use laravel::testing::TestResponse;
use laravel::testing::prelude::*;
use serde_json::json;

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

async fn add(app: &Application, session: &TestResponse, body: serde_json::Value) -> TestResponse {
    app.post("/menu/categories")
        .with_cookies_from(session)
        .header("Accept", "application/json")
        .json(body)
        .await
}

#[laravel::test]
async fn owner_them_danh_muc_co_khung_gio(app: Application) -> laravel::Result<()> {
    let owner = login_as(&app, "owner").await?;

    let response = add(
        &app,
        &owner,
        json!({"name": "  Bữa sáng ", "time_from": "06:00", "time_to": "10:00"}),
    )
    .await;
    response
        .assert_status(201)
        .assert_json_path("name", "Bữa sáng")
        .assert_json_path("visible", true)
        .assert_json_path("time_from", "06:00")
        .assert_json_path("time_to", "10:00");

    let second = add(&app, &owner, json!({"name": "Đồ uống"})).await;
    second.assert_status(201).assert_json_path("sort", 2);

    let list = app
        .get("/menu/categories")
        .with_cookies_from(&owner)
        .header("Accept", "application/json")
        .await;
    list.assert_ok();
    let names: Vec<_> = list
        .json()
        .as_array()
        .unwrap()
        .iter()
        .map(|c| c["name"].clone())
        .collect();
    assert_eq!(names, vec![json!("Bữa sáng"), json!("Đồ uống")]);
    Ok(())
}

#[laravel::test]
async fn validate_ten_trung_ten_va_khung_gio(app: Application) -> laravel::Result<()> {
    let owner = login_as(&app, "owner").await?;
    add(&app, &owner, json!({"name": "Đồ uống"})).await.assert_status(201);

    add(&app, &owner, json!({"name": "đồ uống"})).await.assert_status(422);
    add(&app, &owner, json!({"name": "   "})).await.assert_status(422);
    add(&app, &owner, json!({"name": "a".repeat(61)}))
        .await
        .assert_status(422);
    add(&app, &owner, json!({})).await.assert_status(422);
    add(&app, &owner, json!({"name": "A", "time_from": "06:00"}))
        .await
        .assert_status(422);
    add(
        &app,
        &owner,
        json!({"name": "B", "time_from": "25:00", "time_to": "10:00"}),
    )
    .await
    .assert_status(422);
    add(
        &app,
        &owner,
        json!({"name": "C", "time_from": "06:00", "time_to": "06:00"}),
    )
    .await
    .assert_status(422);
    // Qua nửa đêm hợp lệ.
    add(
        &app,
        &owner,
        json!({"name": "Đêm", "time_from": "18:00", "time_to": "02:00"}),
    )
    .await
    .assert_status(201);
    Ok(())
}

#[laravel::test]
async fn sua_an_hien_va_xoa_khung_gio(app: Application) -> laravel::Result<()> {
    let owner = login_as(&app, "owner").await?;
    let created = add(
        &app,
        &owner,
        json!({"name": "Món chính", "time_from": "06:00", "time_to": "10:00"}),
    )
    .await;
    let id = created.json()["id"].as_i64().unwrap();

    let put = |body: serde_json::Value| {
        app.put(format!("/menu/categories/{id}"))
            .with_cookies_from(&owner)
            .header("Accept", "application/json")
            .json(body)
    };

    put(json!({"visible": false}))
        .await
        .assert_ok()
        .assert_json_path("visible", false)
        .assert_json_path("name", "Món chính")
        .assert_json_path("time_from", "06:00");
    put(json!({"name": "Món chính 2"}))
        .await
        .assert_ok()
        .assert_json_path("name", "Món chính 2");
    put(json!({"time_from": null, "time_to": null}))
        .await
        .assert_ok()
        .assert_json_path("time_from", serde_json::Value::Null);
    put(json!({"time_from": "07:00"})).await.assert_status(422);
    put(json!({"visible": true}))
        .await
        .assert_ok()
        .assert_json_path("visible", true);

    app.put("/menu/categories/999999")
        .with_cookies_from(&owner)
        .header("Accept", "application/json")
        .json(json!({"visible": false}))
        .await
        .assert_status(404);
    Ok(())
}

#[laravel::test]
async fn xoa_mem_va_dung_lai_ten(app: Application) -> laravel::Result<()> {
    let owner = login_as(&app, "owner").await?;
    let created = add(&app, &owner, json!({"name": "Tráng miệng"})).await;
    let id = created.json()["id"].as_i64().unwrap();

    app.delete(format!("/menu/categories/{id}"))
        .with_cookies_from(&owner)
        .header("Accept", "application/json")
        .await
        .assert_status(204);

    app.get(format!("/menu/categories/{id}"))
        .with_cookies_from(&owner)
        .header("Accept", "application/json")
        .await
        .assert_status(404);

    let kept = db::query!("SELECT COUNT(*) FROM categories WHERE id = {id} AND deleted_at IS NOT NULL")
        .scalar::<i64>()
        .await?;
    assert_eq!(kept, Some(1), "xóa mềm vẫn giữ bản ghi");

    add(&app, &owner, json!({"name": "Tráng miệng"}))
        .await
        .assert_status(201);
    Ok(())
}

#[laravel::test]
async fn vai_tro_khac_owner_bi_403_chua_dang_nhap_401(app: Application) -> laravel::Result<()> {
    app.get("/menu/categories")
        .header("Accept", "application/json")
        .await
        .assert_unauthorized();
    app.post("/menu/categories")
        .header("Accept", "application/json")
        .json(json!({"name": "X"}))
        .await
        .assert_unauthorized();

    for role in ["manager", "staff", "kitchen"] {
        let session = login_as(&app, role).await?;
        add(&app, &session, json!({"name": "X"})).await.assert_status(403);
        // Manager đọc được (P-03), còn ghi vẫn chỉ Owner.
        app.get("/menu/categories")
            .with_cookies_from(&session)
            .header("Accept", "application/json")
            .await
            .assert_status(if role == "manager" { 200 } else { 403 });
        app.put("/menu/categories/1")
            .with_cookies_from(&session)
            .header("Accept", "application/json")
            .json(json!({"visible": false}))
            .await
            .assert_status(403);
        app.delete("/menu/categories/1")
            .with_cookies_from(&session)
            .header("Accept", "application/json")
            .await
            .assert_status(403);
    }

    let total = db::query!("SELECT COUNT(*) FROM categories").scalar::<i64>().await?;
    assert_eq!(total, Some(0));
    Ok(())
}

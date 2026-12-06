//! C-09: API nhóm tùy chọn & lựa chọn (`/menu/option-groups`), chỉ Owner.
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

async fn add_group(app: &Application, owner: &TestResponse, body: serde_json::Value) -> TestResponse {
    app.post("/menu/option-groups")
        .with_cookies_from(owner)
        .header("Accept", "application/json")
        .json(body)
        .await
}

async fn create_group(app: &Application, owner: &TestResponse, name: &str, min: i64, max: i64) -> i64 {
    let res = add_group(app, owner, json!({"name": name, "min_select": min, "max_select": max})).await;
    res.assert_status(201);
    res.json()["id"].as_i64().unwrap()
}

async fn add_option(app: &Application, owner: &TestResponse, group: i64, body: serde_json::Value) -> TestResponse {
    app.post(format!("/menu/option-groups/{group}/options"))
        .with_cookies_from(owner)
        .header("Accept", "application/json")
        .json(body)
        .await
}

#[laravel::test]
async fn owner_tao_nhom_va_them_lua_chon(app: Application) -> laravel::Result<()> {
    let owner = login_as(&app, "owner").await?;

    let group_id = create_group(&app, &owner, "Mức đường", 1, 1).await;

    for name in ["0%", "50%", "100%"] {
        add_option(&app, &owner, group_id, json!({"name": name, "price_delta": 0}))
            .await
            .assert_status(201);
    }

    let show = app
        .get(format!("/menu/option-groups/{group_id}"))
        .with_cookies_from(&owner)
        .header("Accept", "application/json")
        .await;
    show.assert_ok().assert_json_path("name", "Mức đường");
    let names: Vec<_> = show.json()["options"]
        .as_array()
        .unwrap()
        .iter()
        .map(|o| o["name"].clone())
        .collect();
    assert_eq!(names, vec![json!("0%"), json!("50%"), json!("100%")]);
    Ok(())
}

#[laravel::test]
async fn validate_ten_nguong_chon_va_gia(app: Application) -> laravel::Result<()> {
    let owner = login_as(&app, "owner").await?;

    add_group(&app, &owner, json!({"name": "", "min_select": 0, "max_select": 1}))
        .await
        .assert_status(422);
    add_group(&app, &owner, json!({"name": "A", "min_select": 2, "max_select": 1}))
        .await
        .assert_status(422);
    add_group(&app, &owner, json!({"name": "A", "min_select": -1, "max_select": 1}))
        .await
        .assert_status(422);
    add_group(&app, &owner, json!({})).await.assert_status(422);

    let group_id = create_group(&app, &owner, "Topping", 0, 3).await;
    add_option(&app, &owner, group_id, json!({"name": "Trân châu", "price_delta": -1}))
        .await
        .assert_status(422);
    add_option(&app, &owner, group_id, json!({"name": "", "price_delta": 0}))
        .await
        .assert_status(422);
    add_option(
        &app,
        &owner,
        group_id,
        json!({"name": "Trân châu", "price_delta": 5000}),
    )
    .await
    .assert_status(201);
    Ok(())
}

#[laravel::test]
async fn sua_lua_chon_het_hang_va_sap_xep_lai(app: Application) -> laravel::Result<()> {
    let owner = login_as(&app, "owner").await?;
    let group_id = create_group(&app, &owner, "Topping", 0, 3).await;
    let a = add_option(
        &app,
        &owner,
        group_id,
        json!({"name": "Trân châu", "price_delta": 5000}),
    )
    .await
    .json()["id"]
        .as_i64()
        .unwrap();
    let b = add_option(&app, &owner, group_id, json!({"name": "Pudding", "price_delta": 5000}))
        .await
        .json()["id"]
        .as_i64()
        .unwrap();

    app.put(format!("/menu/option-groups/{group_id}/options/{a}"))
        .with_cookies_from(&owner)
        .header("Accept", "application/json")
        .json(json!({"sold_out": true}))
        .await
        .assert_ok()
        .assert_json_path("sold_out", true)
        .assert_json_path("name", "Trân châu");

    let reorder = app
        .post(format!("/menu/option-groups/{group_id}/options/reorder"))
        .with_cookies_from(&owner)
        .header("Accept", "application/json")
        .json(json!({"ids": [b, a]}))
        .await;
    reorder.assert_ok();
    let order: Vec<i64> = reorder
        .json()
        .as_array()
        .unwrap()
        .iter()
        .map(|v| v["id"].as_i64().unwrap())
        .collect();
    assert_eq!(order, vec![b, a]);
    Ok(())
}

#[laravel::test]
async fn xoa_mem_nhom_keo_theo_lua_chon(app: Application) -> laravel::Result<()> {
    let owner = login_as(&app, "owner").await?;
    let group_id = create_group(&app, &owner, "Size", 1, 1).await;
    let option_id = add_option(&app, &owner, group_id, json!({"name": "L", "price_delta": 10000}))
        .await
        .json()["id"]
        .as_i64()
        .unwrap();

    app.delete(format!("/menu/option-groups/{group_id}"))
        .with_cookies_from(&owner)
        .header("Accept", "application/json")
        .await
        .assert_status(204);

    app.get(format!("/menu/option-groups/{group_id}"))
        .with_cookies_from(&owner)
        .header("Accept", "application/json")
        .await
        .assert_status(404);

    let kept = db::query!("SELECT COUNT(*) FROM option_groups WHERE id = {group_id} AND deleted_at IS NOT NULL")
        .scalar::<i64>()
        .await?;
    assert_eq!(kept, Some(1), "xóa mềm vẫn giữ nhóm");
    let kept_option = db::query!("SELECT COUNT(*) FROM options WHERE id = {option_id} AND deleted_at IS NOT NULL")
        .scalar::<i64>()
        .await?;
    assert_eq!(kept_option, Some(1), "xóa mềm nhóm phải ẩn luôn lựa chọn bên trong");
    Ok(())
}

#[laravel::test]
async fn vai_tro_khac_owner_bi_403_chua_dang_nhap_401(app: Application) -> laravel::Result<()> {
    app.get("/menu/option-groups")
        .header("Accept", "application/json")
        .await
        .assert_unauthorized();

    for role in ["manager", "staff", "kitchen"] {
        let session = login_as(&app, role).await?;
        add_group(&app, &session, json!({"name": "X", "min_select": 0, "max_select": 1}))
            .await
            .assert_status(403);
        app.get("/menu/option-groups")
            .with_cookies_from(&session)
            .header("Accept", "application/json")
            .await
            .assert_status(403);
    }

    let total = db::query!("SELECT COUNT(*) FROM option_groups").scalar::<i64>().await?;
    assert_eq!(total, Some(0));
    Ok(())
}

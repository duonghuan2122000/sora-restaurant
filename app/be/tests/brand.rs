//! B-01: đọc công khai / Owner sửa thông tin thương hiệu.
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

async fn put_brand(app: &Application, login: &TestResponse, body: serde_json::Value) -> TestResponse {
    app.put("/brand")
        .with_cookies_from(login)
        .header("Accept", "application/json")
        .json(body)
        .await
}

async fn brand_rows() -> i64 {
    db::query!("SELECT COUNT(*) FROM brand_settings")
        .scalar::<i64>()
        .await
        .unwrap()
        .unwrap_or(0)
}

#[laravel::test]
async fn khach_doc_khi_chua_co_ban_ghi_thay_truong_trong(app: Application) {
    app.get("/api/brand")
        .await
        .assert_ok()
        .assert_json_path("name", serde_json::Value::Null)
        .assert_json_path("brand_color", serde_json::Value::Null);
}

#[laravel::test]
async fn owner_luu_lan_dau_va_khach_doc_duoc(app: Application) -> laravel::Result<()> {
    let login = login_as(&app, "owner").await?;
    put_brand(
        &app,
        &login,
        json!({"name": "Sora", "logo_url": "https://cdn/logo.webp", "cover_url": null, "brand_color": "#FF8800"}),
    )
    .await
    .assert_ok()
    .assert_json_path("name", "Sora");

    app.get("/api/brand")
        .await
        .assert_ok()
        .assert_json_path("name", "Sora")
        .assert_json_path("logo_url", "https://cdn/logo.webp")
        .assert_json_path("brand_color", "#FF8800");
    Ok(())
}

#[laravel::test]
async fn luu_nhieu_lan_van_mot_ban_ghi_va_xoa_logo(app: Application) -> laravel::Result<()> {
    let login = login_as(&app, "owner").await?;
    put_brand(&app, &login, json!({"name": "A", "logo_url": "/l.png"}))
        .await
        .assert_ok();
    put_brand(&app, &login, json!({"name": "B", "logo_url": "  "}))
        .await
        .assert_ok();
    put_brand(&app, &login, json!({"name": "C"})).await.assert_ok();

    assert_eq!(brand_rows().await, 1);
    app.get("/api/brand")
        .await
        .assert_json_path("name", "C")
        .assert_json_path("logo_url", serde_json::Value::Null);
    Ok(())
}

#[laravel::test]
async fn vai_tro_khac_owner_bi_403_va_khong_doi_du_lieu(app: Application) -> laravel::Result<()> {
    for role in ["manager", "staff", "kitchen"] {
        let login = login_as(&app, role).await?;
        put_brand(&app, &login, json!({"name": "Hack"}))
            .await
            .assert_forbidden()
            .assert_json_path("code", "forbidden");
    }
    assert_eq!(brand_rows().await, 0);
    Ok(())
}

#[laravel::test]
async fn khach_chua_dang_nhap_sua_bi_401(app: Application) {
    app.put("/brand")
        .header("Accept", "application/json")
        .json(json!({"name": "Hack"}))
        .await
        .assert_unauthorized()
        .assert_json_path("code", "unauthenticated");
}

#[laravel::test]
async fn du_lieu_sai_bi_422_va_giu_nguyen_du_lieu_cu(app: Application) -> laravel::Result<()> {
    let login = login_as(&app, "owner").await?;
    put_brand(&app, &login, json!({"name": "Sora", "brand_color": "#112233"}))
        .await
        .assert_ok();

    let long = "x".repeat(101);
    for (body, field) in [
        (json!({"name": ""}), "name"),
        (json!({"name": long}), "name"),
        (json!({"name": "Sora", "brand_color": "red"}), "brand_color"),
        (json!({"name": "Sora", "brand_color": "#12345"}), "brand_color"),
        (json!({"name": "Sora", "logo_url": "x".repeat(501)}), "logo_url"),
        (json!({"name": "Sora", "cover_url": "x".repeat(501)}), "cover_url"),
    ] {
        put_brand(&app, &login, body)
            .await
            .assert_unprocessable()
            .assert_json_path("code", "validation_failed")
            .assert_json_path_where(&format!("errors.{field}.0"), |message: String| !message.is_empty());
    }

    app.get("/api/brand")
        .await
        .assert_json_path("name", "Sora")
        .assert_json_path("brand_color", "#112233");
    Ok(())
}

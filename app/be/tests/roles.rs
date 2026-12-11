//! A-04: middleware kiểm vai trò, kiểm qua nhóm `/uploads/*` (chỉ Owner + Manager).
use app::models::User;
use laravel::db;
use laravel::model::create;
use laravel::storage;
use laravel::testing::TestResponse;
use laravel::testing::prelude::*;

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
        .json(serde_json::json!({"login": email, "password": "secret-pass"}))
        .await;
    response.assert_ok();
    Ok(response)
}

async fn presign(app: &Application, login: &TestResponse) -> TestResponse {
    app.post("/uploads/presign")
        .with_cookies_from(login)
        .header("Accept", "application/json")
        .json(serde_json::json!({"purpose": "item", "content_type": "image/png", "size": 10}))
        .await
}

#[laravel::test]
async fn owner_va_manager_duoc_qua(app: Application) -> laravel::Result<()> {
    storage::fake("s3")?;
    storage::fake("s3_public")?;
    for role in ["owner", "manager"] {
        let login = login_as(&app, role).await?;
        presign(&app, &login).await.assert_ok();
    }
    Ok(())
}

#[laravel::test]
async fn staff_va_kitchen_bi_403(app: Application) -> laravel::Result<()> {
    storage::fake("s3")?;
    storage::fake("s3_public")?;
    for role in ["staff", "kitchen"] {
        let login = login_as(&app, role).await?;
        presign(&app, &login)
            .await
            .assert_forbidden()
            .assert_json_path("code", "forbidden")
            .assert_json_path("message", "Bạn không có quyền thực hiện thao tác này.");

        app.post("/uploads/confirm")
            .with_cookies_from(&login)
            .header("Accept", "application/json")
            .json(serde_json::json!({"key": "uploads/item/x.png"}))
            .await
            .assert_forbidden();
    }
    Ok(())
}

#[laravel::test]
async fn khach_chua_dang_nhap_bi_401(app: Application) {
    app.post("/uploads/presign")
        .header("Accept", "application/json")
        .json(serde_json::json!({"purpose": "item", "content_type": "image/png", "size": 10}))
        .await
        .assert_unauthorized()
        .assert_json_path("code", "unauthenticated");
}

#[laravel::test]
async fn tai_khoan_bi_khoa_giua_phien_bi_401(app: Application) -> laravel::Result<()> {
    let login = login_as(&app, "manager").await?;
    db::query!("UPDATE users SET active = false WHERE email = 'manager@sora.test'")
        .update()
        .await?;

    presign(&app, &login).await.assert_unauthorized();
    Ok(())
}

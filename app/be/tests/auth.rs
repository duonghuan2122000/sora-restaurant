use app::models::User;
use laravel::model::create;
use laravel::testing::prelude::*;

async fn make_user() -> laravel::Result<User> {
    create!(User {
        name: "Spike",
        email: "spike@sora.test",
        password: "secret-pass"
    })
    .await
}

#[laravel::test]
async fn me_requires_login(app: Application) {
    app.get("/auth/me")
        .header("Accept", "application/json")
        .await
        .assert_unauthorized();
}

#[laravel::test]
async fn login_me_logout_flow(app: Application) -> laravel::Result<()> {
    make_user().await?;

    let login = app
        .post("/auth/login")
        .json(serde_json::json!({"email": "spike@sora.test", "password": "secret-pass"}))
        .await;
    login.assert_ok().assert_json_path("email", "spike@sora.test");

    app.get("/auth/me")
        .with_cookies_from(&login)
        .await
        .assert_ok()
        .assert_json_path("email", "spike@sora.test");

    let logout = app.post("/auth/logout").with_cookies_from(&login).await;
    logout.assert_no_content();

    app.get("/auth/me")
        .header("Accept", "application/json")
        .with_cookies_from(&logout)
        .await
        .assert_unauthorized();

    Ok(())
}

#[laravel::test]
async fn only_the_frontend_origin_is_allowed_by_cors(app: Application) {
    app.get("/auth/csrf")
        .header("Origin", "http://localhost:5173")
        .await
        .assert_header("access-control-allow-origin", "http://localhost:5173")
        .assert_header("access-control-allow-credentials", "true");

    app.get("/auth/csrf")
        .header("Origin", "http://evil.example")
        .await
        .assert_header_missing("access-control-allow-origin");
}

#[laravel::test]
async fn wrong_password_is_rejected(app: Application) -> laravel::Result<()> {
    make_user().await?;

    app.post("/auth/login")
        .json(serde_json::json!({"email": "spike@sora.test", "password": "nope"}))
        .await
        .assert_unprocessable()
        .assert_guest();

    Ok(())
}

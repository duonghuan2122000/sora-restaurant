use app::models::User;
use laravel::db;
use laravel::model::create;
use laravel::testing::prelude::*;
use laravel::time::ToSpan;

async fn make_user() -> laravel::Result<User> {
    create!(User {
        name: "Spike",
        email: "spike@sora.test",
        password: "secret-pass"
    })
    .await
}

async fn make_staff(phone: &str, active: bool) -> laravel::Result<User> {
    create!(User {
        name: "Lê Thu",
        phone: phone,
        password: "secret-pass",
        active: active
    })
    .await
}

async fn make_branch(code: &str) -> laravel::Result<i64> {
    db::query!("INSERT INTO branches (code, name) VALUES ({code}, {code})")
        .insert()
        .await?;
    let row = db::query!("SELECT id FROM branches WHERE code = {code}")
        .select_one()
        .await?
        .unwrap();
    row.try_get::<i64>("id")
}

async fn assign(user: &User, branch_id: i64, station: Option<&str>) -> laravel::Result<()> {
    let user_id = user.id;
    db::query!("INSERT INTO user_branches (user_id, branch_id, station) VALUES ({user_id}, {branch_id}, {station})")
        .insert()
        .await
        .map(|_| ())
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
        .json(serde_json::json!({"login": "spike@sora.test", "password": "secret-pass"}))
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
async fn expired_session_is_rejected(app: Application) -> laravel::Result<()> {
    make_user().await?;

    let login = app
        .post("/auth/login")
        .json(serde_json::json!({"login": "spike@sora.test", "password": "secret-pass"}))
        .await;
    login.assert_ok();

    app.get("/auth/me").with_cookies_from(&login).await.assert_ok();

    // Vượt SESSION_LIFETIME mặc định (120 phút) để giả lập session hết hạn, không cần chờ thật.
    app.travel(121.minutes());

    app.get("/auth/me")
        .header("Accept", "application/json")
        .with_cookies_from(&login)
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
async fn cors_covers_group_root_paths(app: Application) {
    for path in ["/users", "/branches", "/menu/items"] {
        app.get(path)
            .header("Origin", "http://localhost:5173")
            .await
            .assert_header("access-control-allow-origin", "http://localhost:5173");
    }
}

#[laravel::test]
async fn wrong_password_is_rejected(app: Application) -> laravel::Result<()> {
    make_user().await?;

    app.post("/auth/login")
        .json(serde_json::json!({"login": "spike@sora.test", "password": "nope"}))
        .await
        .assert_unprocessable()
        .assert_json_path("code", "invalid_credentials")
        .assert_json_path("message", "Thông tin đăng nhập không đúng.")
        .assert_guest();

    Ok(())
}

#[laravel::test]
async fn unknown_account_gets_the_same_error_as_a_wrong_password(app: Application) -> laravel::Result<()> {
    make_user().await?;

    app.post("/auth/login")
        .json(serde_json::json!({"login": "nobody@sora.test", "password": "secret-pass"}))
        .await
        .assert_unprocessable()
        .assert_json_path("code", "invalid_credentials")
        .assert_json_path("message", "Thông tin đăng nhập không đúng.");

    Ok(())
}

#[laravel::test]
async fn login_accepts_phone_number(app: Application) -> laravel::Result<()> {
    make_staff("0901234567", true).await?;

    app.post("/auth/login")
        .json(serde_json::json!({"login": "090 123 4567", "password": "secret-pass"}))
        .await
        .assert_ok()
        .assert_json_path("phone", "0901234567");

    Ok(())
}

#[laravel::test]
async fn inactive_account_cannot_log_in(app: Application) -> laravel::Result<()> {
    make_staff("0907654321", false).await?;

    app.post("/auth/login")
        .json(serde_json::json!({"login": "0907654321", "password": "secret-pass"}))
        .await
        .assert_unprocessable()
        .assert_json_path("code", "invalid_credentials")
        .assert_json_path("message", "Thông tin đăng nhập không đúng.");

    Ok(())
}

#[laravel::test]
async fn me_lists_assigned_branches(app: Application) -> laravel::Result<()> {
    let user = make_staff("0903000111", true).await?;
    let branch = make_branch("q1").await?;
    assign(&user, branch, Some("bar")).await?;

    let login = app
        .post("/auth/login")
        .json(serde_json::json!({"login": "0903000111", "password": "secret-pass"}))
        .await;
    login.assert_ok();

    app.get("/auth/me")
        .with_cookies_from(&login)
        .await
        .assert_ok()
        .assert_json_path("role", "staff")
        .assert_json_path("branches.0.code", "q1")
        .assert_json_path("branches.0.station", "bar");

    Ok(())
}

#[laravel::test]
async fn me_returns_empty_branch_list_when_none_assigned(app: Application) -> laravel::Result<()> {
    make_staff("0903000222", true).await?;

    let login = app
        .post("/auth/login")
        .json(serde_json::json!({"login": "0903000222", "password": "secret-pass"}))
        .await;
    login.assert_ok();

    app.get("/auth/me")
        .with_cookies_from(&login)
        .await
        .assert_ok()
        .assert_json_path("branches", serde_json::json!([]));

    Ok(())
}

#[laravel::test]
async fn deactivating_an_account_ends_its_existing_session(app: Application) -> laravel::Result<()> {
    let user = make_staff("0903000333", true).await?;

    let login = app
        .post("/auth/login")
        .json(serde_json::json!({"login": "0903000333", "password": "secret-pass"}))
        .await;
    login.assert_ok();

    let user_id = user.id;
    db::query!("UPDATE users SET active = false WHERE id = {user_id}")
        .update()
        .await?;

    app.get("/auth/me")
        .header("Accept", "application/json")
        .with_cookies_from(&login)
        .await
        .assert_unauthorized();

    Ok(())
}

#[laravel::test]
async fn login_returns_assigned_branches_like_me(app: Application) -> laravel::Result<()> {
    let user = make_staff("0901234568", true).await?;
    let branch = make_branch("Q1").await?;
    assign(&user, branch, Some("bep")).await?;

    app.post("/auth/login")
        .json(serde_json::json!({"login": "0901234568", "password": "secret-pass"}))
        .await
        .assert_ok()
        .assert_json_path("branches.0.id", branch)
        .assert_json_path("branches.0.station", "bep");

    Ok(())
}

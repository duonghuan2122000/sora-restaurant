use app::models::User;
use laravel::model::create;
use laravel::testing::TestResponse;
use laravel::testing::prelude::*;
use serde_json::json;

const IP_X: [u8; 4] = [10, 0, 0, 1];
const IP_Y: [u8; 4] = [10, 0, 0, 2];

async fn make_user(email: &str) -> laravel::Result<User> {
    create!(User {
        name: "Lê Thu",
        email: email,
        password: "secret-pass"
    })
    .await
}

async fn login(app: &Application, ip: [u8; 4], login: &str, password: &str) -> TestResponse {
    app.post("/auth/login")
        .with_ip(ip)
        .json(json!({"login": login, "password": password}))
        .await
}

async fn fail_times(app: &Application, ip: [u8; 4], login_name: &str, times: usize) {
    for _ in 0..times {
        login(app, ip, login_name, "wrong-pass")
            .await
            .assert_unprocessable()
            .assert_json_path("code", "invalid_credentials");
    }
}

#[laravel::test]
async fn fifth_failure_is_normal_then_even_the_right_password_is_locked(app: Application) -> laravel::Result<()> {
    make_user("thu@sora.test").await?;
    fail_times(&app, IP_X, "thu@sora.test", 5).await;

    let locked = login(&app, IP_X, "thu@sora.test", "secret-pass").await;
    locked
        .assert_status(429)
        .assert_json_path("code", "too_many_requests")
        .assert_header_present("retry-after");
    let message = locked.json()["message"].as_str().unwrap_or_default().to_owned();
    assert!(message.contains("giây"), "thông báo phải có số giây: {message}");
    Ok(())
}

#[laravel::test]
async fn lock_lifts_once_an_attempt_is_given_back(app: Application) -> laravel::Result<()> {
    make_user("thu@sora.test").await?;
    fail_times(&app, IP_X, "thu@sora.test", 5).await;
    login(&app, IP_X, "thu@sora.test", "secret-pass")
        .await
        .assert_status(429);

    app.travel(3.minutes());
    login(&app, IP_X, "thu@sora.test", "secret-pass").await.assert_ok();
    Ok(())
}

#[laravel::test]
async fn successful_login_resets_the_account_counter(app: Application) -> laravel::Result<()> {
    make_user("thu@sora.test").await?;
    fail_times(&app, IP_X, "thu@sora.test", 4).await;
    login(&app, IP_X, "thu@sora.test", "secret-pass").await.assert_ok();

    fail_times(&app, IP_X, "thu@sora.test", 5).await;
    login(&app, IP_X, "thu@sora.test", "secret-pass")
        .await
        .assert_status(429);
    Ok(())
}

#[laravel::test]
async fn lock_is_scoped_to_account_and_ip(app: Application) -> laravel::Result<()> {
    make_user("thu@sora.test").await?;
    make_user("an@sora.test").await?;
    fail_times(&app, IP_X, "thu@sora.test", 5).await;
    login(&app, IP_X, "thu@sora.test", "secret-pass")
        .await
        .assert_status(429);

    login(&app, IP_Y, "thu@sora.test", "secret-pass").await.assert_ok();
    login(&app, IP_X, "an@sora.test", "secret-pass").await.assert_ok();
    Ok(())
}

#[laravel::test]
async fn ip_is_locked_after_twenty_failures_across_accounts(app: Application) -> laravel::Result<()> {
    make_user("thu@sora.test").await?;
    for i in 0..5 {
        fail_times(&app, IP_X, &format!("ghost{i}@sora.test"), 4).await;
    }

    login(&app, IP_X, "thu@sora.test", "secret-pass")
        .await
        .assert_status(429)
        .assert_json_path("code", "too_many_requests");
    login(&app, IP_Y, "thu@sora.test", "secret-pass").await.assert_ok();
    Ok(())
}

#[laravel::test]
async fn unknown_account_is_locked_the_same_way(app: Application) -> laravel::Result<()> {
    fail_times(&app, IP_X, "ghost@sora.test", 5).await;
    login(&app, IP_X, "ghost@sora.test", "whatever")
        .await
        .assert_status(429);
    Ok(())
}

#[laravel::test]
async fn login_spelling_variants_share_one_counter(app: Application) -> laravel::Result<()> {
    make_user("thu@sora.test").await?;
    fail_times(&app, IP_X, "thu@sora.test", 3).await;
    fail_times(&app, IP_X, " THU@sora.test ", 2).await;
    login(&app, IP_X, "Thu@Sora.Test", "secret-pass")
        .await
        .assert_status(429);
    Ok(())
}

#[laravel::test]
async fn invalid_input_is_not_counted(app: Application) -> laravel::Result<()> {
    make_user("thu@sora.test").await?;
    for _ in 0..6 {
        app.post("/auth/login")
            .with_ip(IP_X)
            .json(json!({"login": "thu@sora.test"}))
            .await
            .assert_unprocessable()
            .assert_json_path("code", "validation_failed");
    }
    login(&app, IP_X, "thu@sora.test", "secret-pass").await.assert_ok();
    Ok(())
}

#[laravel::test]
async fn counters_live_in_the_shared_database_store(app: Application) -> laravel::Result<()> {
    make_user("thu@sora.test").await?;
    fail_times(&app, IP_X, "thu@sora.test", 2).await;

    // Bộ đếm nằm trong bảng `cache` (dùng chung giữa tiến trình, không mất khi khởi động lại), không phải bộ nhớ tiến trình.
    let row = laravel::db::query!("SELECT COUNT(*) AS n FROM cache")
        .select_one()
        .await?
        .expect("có hàng đếm");
    let n: i64 = row.try_get("n")?;
    assert!(
        n >= 2,
        "phải có bộ đếm cặp tài khoản+IP và bộ đếm IP trong bảng cache, có {n}"
    );
    Ok(())
}

use app::events::BroadcastSpikePrivate;
use app::models::User;
use laravel::broadcast;
use laravel::model::create;
use laravel::testing::prelude::*;

async fn login(app: &Application) -> laravel::Result<laravel::testing::TestResponse> {
    create!(User {
        name: "Spike",
        email: "spike@sora.test",
        password: "secret-pass"
    })
    .await?;
    Ok(app
        .post("/auth/login")
        .json(serde_json::json!({"email": "spike@sora.test", "password": "secret-pass"}))
        .await)
}

/// Kết nối `discard` mặc định của test không ký được quyền nghe (luôn 403), nên dùng `reverb` với khóa giả.
fn app_with_reverb() -> Application {
    app::testing::configure()
        .with_envs([
            ("BROADCAST_CONNECTION", "reverb"),
            ("REVERB_APP_ID", "test"),
            ("REVERB_APP_KEY", "test-key"),
            ("REVERB_APP_SECRET", "test-secret"),
        ])
        .create()
}

fn auth_form(channel: &str) -> serde_json::Value {
    serde_json::json!({"socket_id": "1234.5678", "channel_name": channel})
}

#[laravel::test(app = app_with_reverb)]
async fn logged_in_user_is_authorized_for_private_channel(app: Application) -> laravel::Result<()> {
    let login = login(&app).await?;
    app.post("/broadcasting/auth")
        .with_cookies_from(&login)
        .json(auth_form("private-spike.private"))
        .await
        .assert_ok();
    Ok(())
}

#[laravel::test(app = app_with_reverb)]
async fn guest_is_denied_private_channel(app: Application) {
    app.post("/broadcasting/auth")
        .json(auth_form("private-spike.private"))
        .await
        .assert_forbidden();
}

#[laravel::test(app = app_with_reverb)]
async fn logged_out_user_is_denied(app: Application) -> laravel::Result<()> {
    let login = login(&app).await?;
    let logout = app.post("/auth/logout").with_cookies_from(&login).await;
    app.post("/broadcasting/auth")
        .with_cookies_from(&logout)
        .json(auth_form("private-spike.private"))
        .await
        .assert_forbidden();
    Ok(())
}

#[laravel::test(app = app_with_reverb)]
async fn logged_in_user_is_denied_by_channel_rule(app: Application) -> laravel::Result<()> {
    let login = login(&app).await?;
    app.post("/broadcasting/auth")
        .with_cookies_from(&login)
        .json(auth_form("private-spike.denied"))
        .await
        .assert_forbidden();
    Ok(())
}

#[laravel::test(app = app_with_reverb)]
async fn unregistered_channel_is_denied(app: Application) -> laravel::Result<()> {
    let login = login(&app).await?;
    app.post("/broadcasting/auth")
        .with_cookies_from(&login)
        .json(auth_form("private-spike.unknown"))
        .await
        .assert_forbidden();
    Ok(())
}

#[laravel::test]
async fn private_spike_event_broadcasts_on_private_channel(_app: Application) -> laravel::Result<()> {
    let broadcasts = broadcast::fake();
    BroadcastSpikePrivate {
        message: "private".into(),
    }
    .dispatch()
    .await?;
    broadcasts.assert_broadcasted_where::<BroadcastSpikePrivate>(|event| {
        event.channels == ["private-spike.private"] && event.payload["message"] == "private"
    });
    Ok(())
}

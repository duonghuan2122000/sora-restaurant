//! A-12: khóa hoặc đặt lại mật khẩu thu hồi mọi phiên đang mở của đúng người đó.
use app::models::User;
use laravel::db;
use laravel::model::create;
use laravel::testing::TestResponse;
use laravel::testing::prelude::*;
use serde_json::{Value, json};

async fn branch(code: &str) -> laravel::Result<i64> {
    db::query!("INSERT INTO branches (code, name) VALUES ({code}, {code})")
        .insert()
        .await?;
    let row = db::query!("SELECT id FROM branches WHERE code = {code}")
        .select_one()
        .await?
        .expect("vừa tạo chi nhánh");
    row.try_get("id")
}

async fn user(name: &str, role: &str, branches: &[i64]) -> laravel::Result<User> {
    let email = format!("{name}@sora.test");
    let user = create!(User {
        name: name,
        email: email,
        password: "secret-pass",
        role: role
    })
    .await?;
    for branch_id in branches {
        db::query!("INSERT INTO user_branches (user_id, branch_id) VALUES ({user.id}, {branch_id})")
            .insert()
            .await?;
    }
    Ok(user)
}

async fn login_as(app: &Application, user: &User, password: &str) -> TestResponse {
    let response = app
        .post("/auth/login")
        .json(json!({"login": user.email, "password": password}))
        .await;
    response.assert_ok();
    response
}

async fn act(app: &Application, session: &TestResponse, id: i64, action: &str, body: Value) -> TestResponse {
    app.post(format!("/users/{id}/{action}"))
        .with_cookies_from(session)
        .header("Accept", "application/json")
        .json(body)
        .await
}

async fn me(app: &Application, session: &TestResponse) -> TestResponse {
    app.get("/auth/me")
        .with_cookies_from(session)
        .header("Accept", "application/json")
        .await
}

#[laravel::test]
async fn khoa_thu_hoi_moi_phien_cua_nguoi_do(app: Application) -> laravel::Result<()> {
    let a = branch("sora-a").await?;
    let owner = user("owner", "owner", &[]).await?;
    let staff = user("staff", "staff", &[a]).await?;
    let other = user("other", "staff", &[a]).await?;

    // Hai phiên (hai thiết bị) của nhân viên, một phiên của người khác, một của Owner.
    let phone = login_as(&app, &staff, "secret-pass").await;
    let tablet = login_as(&app, &staff, "secret-pass").await;
    let other_session = login_as(&app, &other, "secret-pass").await;
    let owner_session = login_as(&app, &owner, "secret-pass").await;
    me(&app, &phone).await.assert_ok();

    act(&app, &owner_session, staff.id, "deactivate", json!({}))
        .await
        .assert_ok();

    me(&app, &phone).await.assert_unauthorized();
    me(&app, &tablet).await.assert_unauthorized();
    me(&app, &other_session).await.assert_ok();
    me(&app, &owner_session).await.assert_ok();

    // Mở khóa sau khi phiên cũ đã bị từ chối: phiên cũ không sống lại, đăng nhập mới dùng được.
    act(&app, &owner_session, staff.id, "activate", json!({}))
        .await
        .assert_ok();
    me(&app, &phone).await.assert_unauthorized();
    let fresh = login_as(&app, &staff, "secret-pass").await;
    me(&app, &fresh).await.assert_ok();
    Ok(())
}

#[laravel::test]
async fn dat_lai_mat_khau_thu_hoi_moi_phien_cua_nguoi_do(app: Application) -> laravel::Result<()> {
    let a = branch("sora-a").await?;
    let owner = user("owner", "owner", &[]).await?;
    let staff = user("staff", "staff", &[a]).await?;
    let other = user("other", "staff", &[a]).await?;

    let phone = login_as(&app, &staff, "secret-pass").await;
    let tablet = login_as(&app, &staff, "secret-pass").await;
    let other_session = login_as(&app, &other, "secret-pass").await;
    let owner_session = login_as(&app, &owner, "secret-pass").await;

    act(
        &app,
        &owner_session,
        staff.id,
        "password",
        json!({"password": "matkhau-moi-1"}),
    )
    .await
    .assert_ok();

    me(&app, &phone).await.assert_unauthorized();
    me(&app, &tablet).await.assert_unauthorized();
    me(&app, &other_session).await.assert_ok();
    me(&app, &owner_session).await.assert_ok();

    let fresh = login_as(&app, &staff, "matkhau-moi-1").await;
    me(&app, &fresh).await.assert_ok();
    Ok(())
}

#[laravel::test]
async fn thao_tac_that_bai_khong_thu_hoi_phien(app: Application) -> laravel::Result<()> {
    let a = branch("sora-a").await?;
    let b = branch("sora-b").await?;
    let manager = user("manager", "manager", &[a]).await?;
    let outsider = user("outsider", "staff", &[b]).await?;
    let owner = user("owner", "owner", &[]).await?;

    let outsider_session = login_as(&app, &outsider, "secret-pass").await;
    let manager_session = login_as(&app, &manager, "secret-pass").await;
    let owner_session = login_as(&app, &owner, "secret-pass").await;

    // Ngoài phạm vi → 403; mật khẩu ngắn → 422; không ai bị đăng xuất.
    act(&app, &manager_session, outsider.id, "deactivate", json!({}))
        .await
        .assert_forbidden();
    act(
        &app,
        &manager_session,
        outsider.id,
        "password",
        json!({"password": "matkhau-moi-1"}),
    )
    .await
    .assert_forbidden();
    act(
        &app,
        &owner_session,
        outsider.id,
        "password",
        json!({"password": "ngan"}),
    )
    .await
    .assert_unprocessable();

    me(&app, &outsider_session).await.assert_ok();
    me(&app, &manager_session).await.assert_ok();
    Ok(())
}

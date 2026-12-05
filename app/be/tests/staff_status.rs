//! A-09: khóa/mở tài khoản và đặt lại mật khẩu qua `/users/{id}/deactivate|activate|password`.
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

async fn try_login(app: &Application, user: &User, password: &str) -> TestResponse {
    app.post("/auth/login")
        .json(json!({"login": user.email, "password": password}))
        .await
}

async fn login_as(app: &Application, user: &User) -> TestResponse {
    let response = try_login(app, user, "secret-pass").await;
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

async fn count_audit(action: &str) -> laravel::Result<usize> {
    Ok(db::query!("SELECT id FROM audit_logs WHERE action = {action}")
        .select()
        .await?
        .len())
}

#[laravel::test]
async fn owner_khoa_roi_mo_khoa(app: Application) -> laravel::Result<()> {
    let a = branch("sora-a").await?;
    let owner = user("owner", "owner", &[]).await?;
    let staff = user("staff", "staff", &[a]).await?;

    // Nhân viên đang đăng nhập; sau khi bị khóa phiên cũ không dùng được.
    let staff_session = login_as(&app, &staff).await;
    let session = login_as(&app, &owner).await;

    let response = act(&app, &session, staff.id, "deactivate", json!({})).await;
    response.assert_ok();
    assert_eq!(response.json()["active"], false);
    assert!(response.json().get("password").is_none());

    try_login(&app, &staff, "secret-pass").await.assert_unprocessable();
    app.get("/auth/me")
        .with_cookies_from(&staff_session)
        .header("Accept", "application/json")
        .await
        .assert_unauthorized();

    // Idempotent
    act(&app, &session, staff.id, "deactivate", json!({})).await.assert_ok();

    let response = act(&app, &session, staff.id, "activate", json!({})).await;
    response.assert_ok();
    assert_eq!(response.json()["active"], true);
    login_as(&app, &staff).await;

    assert_eq!(count_audit("user.deactivate").await?, 2);
    assert_eq!(count_audit("user.activate").await?, 1);
    Ok(())
}

#[laravel::test]
async fn dat_lai_mat_khau(app: Application) -> laravel::Result<()> {
    let a = branch("sora-a").await?;
    let owner = user("owner", "owner", &[]).await?;
    let staff = user("staff", "staff", &[a]).await?;
    let session = login_as(&app, &owner).await;

    let response = act(
        &app,
        &session,
        staff.id,
        "password",
        json!({"password": "matkhau-moi-1"}),
    )
    .await;
    response.assert_ok();
    assert!(response.json().get("password").is_none());

    try_login(&app, &staff, "secret-pass").await.assert_unprocessable();
    try_login(&app, &staff, "matkhau-moi-1").await.assert_ok();

    // Mật khẩu thiếu / ngắn → 422
    act(&app, &session, staff.id, "password", json!({"password": "ngan"}))
        .await
        .assert_unprocessable();
    act(&app, &session, staff.id, "password", json!({}))
        .await
        .assert_unprocessable();

    // Nhật ký không chứa mật khẩu
    let rows = db::query!("SELECT `before`, `after` FROM audit_logs WHERE action = 'user.reset_password'")
        .select()
        .await?;
    assert_eq!(rows.len(), 1);
    let text = format!(
        "{:?}{:?}",
        rows[0].try_get::<Option<serde_json::Value>>("before")?,
        rows[0].try_get::<Option<serde_json::Value>>("after")?
    );
    assert!(!text.contains("matkhau"));
    Ok(())
}

#[laravel::test]
async fn dat_lai_mat_khau_tai_khoan_dang_khoa_van_khoa(app: Application) -> laravel::Result<()> {
    let a = branch("sora-a").await?;
    let owner = user("owner", "owner", &[]).await?;
    let staff = user("staff", "staff", &[a]).await?;
    let session = login_as(&app, &owner).await;

    act(&app, &session, staff.id, "deactivate", json!({})).await.assert_ok();
    let response = act(
        &app,
        &session,
        staff.id,
        "password",
        json!({"password": "matkhau-moi-1"}),
    )
    .await;
    response.assert_ok();
    assert_eq!(response.json()["active"], false);
    try_login(&app, &staff, "matkhau-moi-1").await.assert_unprocessable();
    Ok(())
}

#[laravel::test]
async fn manager_dung_pham_vi(app: Application) -> laravel::Result<()> {
    let (a, b) = (branch("sora-a").await?, branch("sora-b").await?);
    let owner = user("owner", "owner", &[]).await?;
    let manager = user("manager", "manager", &[a]).await?;
    let other_manager = user("manager2", "manager", &[a]).await?;
    let sa = user("sa", "staff", &[a]).await?;
    let sb = user("sb", "kitchen", &[b]).await?;
    let session = login_as(&app, &manager).await;

    act(&app, &session, sa.id, "deactivate", json!({})).await.assert_ok();
    act(&app, &session, sa.id, "activate", json!({})).await.assert_ok();
    act(&app, &session, sa.id, "password", json!({"password": "matkhau-moi-1"}))
        .await
        .assert_ok();

    // Ngoài chi nhánh, không tồn tại → 403
    for action in ["deactivate", "activate"] {
        act(&app, &session, sb.id, action, json!({})).await.assert_forbidden();
        act(&app, &session, 999_999, action, json!({})).await.assert_forbidden();
    }
    act(&app, &session, sb.id, "password", json!({"password": "matkhau-moi-1"}))
        .await
        .assert_forbidden();

    // Manager khác và Owner → 403
    act(&app, &session, other_manager.id, "deactivate", json!({}))
        .await
        .assert_forbidden();
    act(&app, &session, owner.id, "deactivate", json!({}))
        .await
        .assert_forbidden();
    act(
        &app,
        &session,
        owner.id,
        "password",
        json!({"password": "matkhau-moi-1"}),
    )
    .await
    .assert_forbidden();

    // Tự khóa mình → 403
    act(&app, &session, manager.id, "deactivate", json!({}))
        .await
        .assert_forbidden();
    Ok(())
}

#[laravel::test]
async fn owner_khong_tu_khoa_va_404(app: Application) -> laravel::Result<()> {
    let owner = user("owner", "owner", &[]).await?;
    let session = login_as(&app, &owner).await;

    act(&app, &session, owner.id, "deactivate", json!({}))
        .await
        .assert_forbidden();
    act(
        &app,
        &session,
        owner.id,
        "password",
        json!({"password": "matkhau-moi-1"}),
    )
    .await
    .assert_forbidden();
    act(&app, &session, 999_999, "deactivate", json!({}))
        .await
        .assert_not_found();
    Ok(())
}

#[laravel::test]
async fn staff_kitchen_va_khach_bi_chan(app: Application) -> laravel::Result<()> {
    let a = branch("sora-a").await?;
    let staff = user("staff", "staff", &[a]).await?;
    let kitchen = user("kitchen", "kitchen", &[a]).await?;
    let target = user("target", "staff", &[a]).await?;

    for actor in [&staff, &kitchen] {
        let session = login_as(&app, actor).await;
        act(&app, &session, target.id, "deactivate", json!({}))
            .await
            .assert_forbidden();
        act(
            &app,
            &session,
            target.id,
            "password",
            json!({"password": "matkhau-moi-1"}),
        )
        .await
        .assert_forbidden();
    }

    app.post(format!("/users/{}/deactivate", target.id))
        .header("Accept", "application/json")
        .await
        .assert_unauthorized();
    Ok(())
}

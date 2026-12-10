//! RT-01: ủy quyền kênh `branch.{id}.service`, `branch.{id}.kitchen`.
use app::models::User;
use laravel::db;
use laravel::model::create;
use laravel::testing::TestResponse;
use laravel::testing::prelude::*;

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

async fn user(role: &str) -> laravel::Result<User> {
    let email = format!("{role}@sora.test");
    create!(User {
        name: "Người thử",
        email: email,
        password: "secret-pass",
        role: role
    })
    .await
}

async fn assign(user: &User, branch_id: i64) -> laravel::Result<()> {
    db::query!("INSERT INTO user_branches (user_id, branch_id) VALUES ({user.id}, {branch_id})")
        .insert()
        .await?;
    Ok(())
}

async fn login(app: &Application, user: &User) -> TestResponse {
    let response = app
        .post("/auth/login")
        .json(serde_json::json!({"login": user.email, "password": "secret-pass"}))
        .await;
    response.assert_ok();
    response
}

fn auth_form(channel: &str) -> serde_json::Value {
    serde_json::json!({"socket_id": "1234.5678", "channel_name": channel})
}

async fn auth(app: &Application, session: Option<&TestResponse>, channel: &str) -> TestResponse {
    let request = app.post("/broadcasting/auth").json(auth_form(channel));
    match session {
        Some(session) => request.with_cookies_from(session).await,
        None => request.await,
    }
}

#[laravel::test(app = app_with_reverb)]
async fn staff_nghe_duoc_kenh_service_chi_nhanh_duoc_giao(app: Application) -> laravel::Result<()> {
    let a = branch("sora-a").await?;
    let staff = user("staff").await?;
    assign(&staff, a).await?;
    let session = login(&app, &staff).await;

    auth(&app, Some(&session), &format!("private-branch.{a}.service"))
        .await
        .assert_ok();
    Ok(())
}

#[laravel::test(app = app_with_reverb)]
async fn staff_bi_tu_choi_kenh_service_chi_nhanh_khac(app: Application) -> laravel::Result<()> {
    let (a, b) = (branch("sora-a").await?, branch("sora-b").await?);
    let staff = user("staff").await?;
    assign(&staff, a).await?;
    let session = login(&app, &staff).await;

    auth(&app, Some(&session), &format!("private-branch.{b}.service"))
        .await
        .assert_forbidden();
    Ok(())
}

#[laravel::test(app = app_with_reverb)]
async fn kitchen_nghe_duoc_kenh_kitchen_chi_nhanh_duoc_giao(app: Application) -> laravel::Result<()> {
    let a = branch("sora-a").await?;
    let kitchen = user("kitchen").await?;
    assign(&kitchen, a).await?;
    let session = login(&app, &kitchen).await;

    auth(&app, Some(&session), &format!("private-branch.{a}.kitchen"))
        .await
        .assert_ok();
    Ok(())
}

#[laravel::test(app = app_with_reverb)]
async fn staff_bi_tu_choi_kenh_kitchen(app: Application) -> laravel::Result<()> {
    let a = branch("sora-a").await?;
    let staff = user("staff").await?;
    assign(&staff, a).await?;
    let session = login(&app, &staff).await;

    auth(&app, Some(&session), &format!("private-branch.{a}.kitchen"))
        .await
        .assert_forbidden();
    Ok(())
}

#[laravel::test(app = app_with_reverb)]
async fn kitchen_bi_tu_choi_kenh_service(app: Application) -> laravel::Result<()> {
    let a = branch("sora-a").await?;
    let kitchen = user("kitchen").await?;
    assign(&kitchen, a).await?;
    let session = login(&app, &kitchen).await;

    auth(&app, Some(&session), &format!("private-branch.{a}.service"))
        .await
        .assert_forbidden();
    Ok(())
}

#[laravel::test(app = app_with_reverb)]
async fn owner_va_manager_nghe_duoc_ca_hai_kenh_chi_nhanh_quan_ly(app: Application) -> laravel::Result<()> {
    let a = branch("sora-a").await?;

    let owner = user("owner").await?;
    let owner_session = login(&app, &owner).await;
    auth(&app, Some(&owner_session), &format!("private-branch.{a}.service"))
        .await
        .assert_ok();
    auth(&app, Some(&owner_session), &format!("private-branch.{a}.kitchen"))
        .await
        .assert_ok();

    let manager = user("manager").await?;
    assign(&manager, a).await?;
    let manager_session = login(&app, &manager).await;
    auth(&app, Some(&manager_session), &format!("private-branch.{a}.service"))
        .await
        .assert_ok();
    auth(&app, Some(&manager_session), &format!("private-branch.{a}.kitchen"))
        .await
        .assert_ok();
    Ok(())
}

#[laravel::test(app = app_with_reverb)]
async fn manager_bi_tu_choi_chi_nhanh_khong_duoc_giao(app: Application) -> laravel::Result<()> {
    let (a, b) = (branch("sora-a").await?, branch("sora-b").await?);
    let manager = user("manager").await?;
    assign(&manager, a).await?;
    let session = login(&app, &manager).await;

    auth(&app, Some(&session), &format!("private-branch.{b}.service"))
        .await
        .assert_forbidden();
    Ok(())
}

#[laravel::test(app = app_with_reverb)]
async fn chua_dang_nhap_bi_tu_choi(app: Application) -> laravel::Result<()> {
    let a = branch("sora-a").await?;
    auth(&app, None, &format!("private-branch.{a}.service"))
        .await
        .assert_forbidden();
    auth(&app, None, &format!("private-branch.{a}.kitchen"))
        .await
        .assert_forbidden();
    Ok(())
}

#[laravel::test(app = app_with_reverb)]
async fn chi_nhanh_khong_ton_tai_bi_tu_choi(app: Application) -> laravel::Result<()> {
    let staff = user("staff").await?;
    let session = login(&app, &staff).await;

    auth(&app, Some(&session), "private-branch.999999.service")
        .await
        .assert_forbidden();
    Ok(())
}

#[laravel::test(app = app_with_reverb)]
async fn chu_tai_khoan_nghe_duoc_kenh_user_cua_minh(app: Application) -> laravel::Result<()> {
    let manager = user("manager").await?;
    let session = login(&app, &manager).await;

    auth(&app, Some(&session), &format!("private-user.{}", manager.id))
        .await
        .assert_ok();
    Ok(())
}

#[laravel::test(app = app_with_reverb)]
async fn khong_nghe_duoc_kenh_user_cua_nguoi_khac_ke_ca_owner(app: Application) -> laravel::Result<()> {
    let (owner, staff) = (user("owner").await?, user("staff").await?);
    let session = login(&app, &owner).await;

    auth(&app, Some(&session), &format!("private-user.{}", staff.id))
        .await
        .assert_forbidden();
    Ok(())
}

#[laravel::test(app = app_with_reverb)]
async fn chua_dang_nhap_bi_tu_choi_kenh_user(app: Application) -> laravel::Result<()> {
    let staff = user("staff").await?;

    auth(&app, None, &format!("private-user.{}", staff.id))
        .await
        .assert_forbidden();
    Ok(())
}

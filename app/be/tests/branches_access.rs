//! A-05: kiểm chi nhánh được giao, qua `GET /auth/branches/{branch}` và `branch_scope`.
use app::http::middleware::branches::{BranchScope, branch_scope};
use app::models::User;
use laravel::db;
use laravel::model::create;
use laravel::testing::TestResponse;
use laravel::testing::prelude::*;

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

async fn assign(user: &User, branch_id: i64, station: Option<&str>) -> laravel::Result<()> {
    db::query!("INSERT INTO user_branches (user_id, branch_id, station) VALUES ({user.id}, {branch_id}, {station})")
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

async fn show(app: &Application, login: &TestResponse, branch: impl std::fmt::Display) -> TestResponse {
    app.get(format!("/auth/branches/{branch}"))
        .with_cookies_from(login)
        .header("Accept", "application/json")
        .await
}

#[laravel::test]
async fn staff_chi_nhanh_a_doc_chi_nhanh_b_bi_403(app: Application) -> laravel::Result<()> {
    let (a, b) = (branch("sora-a").await?, branch("sora-b").await?);
    let staff = user("staff").await?;
    assign(&staff, a, None).await?;
    let session = login(&app, &staff).await;

    show(&app, &session, a)
        .await
        .assert_ok()
        .assert_json_path("id", a)
        .assert_json_path("code", "sora-a");

    show(&app, &session, b)
        .await
        .assert_forbidden()
        .assert_json_path("code", "forbidden")
        .assert_json_path("message", "Bạn không được giao chi nhánh này.");
    Ok(())
}

#[laravel::test]
async fn manager_nhieu_chi_nhanh(app: Application) -> laravel::Result<()> {
    let (a, b, c) = (
        branch("sora-a").await?,
        branch("sora-b").await?,
        branch("sora-c").await?,
    );
    let manager = user("manager").await?;
    assign(&manager, a, None).await?;
    assign(&manager, b, None).await?;
    let session = login(&app, &manager).await;

    show(&app, &session, a).await.assert_ok();
    show(&app, &session, b).await.assert_ok();
    show(&app, &session, c).await.assert_forbidden();

    assert_eq!(branch_scope(&manager).await?, BranchScope::Only(vec![a, b]));
    Ok(())
}

#[laravel::test]
async fn owner_moi_chi_nhanh_va_404_khi_khong_ton_tai(app: Application) -> laravel::Result<()> {
    let (a, b) = (branch("sora-a").await?, branch("sora-b").await?);
    let owner = user("owner").await?;
    let session = login(&app, &owner).await;

    show(&app, &session, a)
        .await
        .assert_ok()
        .assert_json_path("station", serde_json::Value::Null);
    show(&app, &session, b).await.assert_ok();
    show(&app, &session, b + 1000)
        .await
        .assert_not_found()
        .assert_json_path("code", "not_found");

    assert_eq!(branch_scope(&owner).await?, BranchScope::All);
    Ok(())
}

#[laravel::test]
async fn nguoi_khac_khong_biet_chi_nhanh_co_ton_tai(app: Application) -> laravel::Result<()> {
    let a = branch("sora-a").await?;
    let staff = user("staff").await?;
    assign(&staff, a, None).await?;
    let session = login(&app, &staff).await;

    show(&app, &session, a + 1000).await.assert_forbidden();
    show(&app, &session, "abc").await.assert_not_found();
    Ok(())
}

#[laravel::test]
async fn kitchen_thay_tram_cua_minh(app: Application) -> laravel::Result<()> {
    let a = branch("sora-a").await?;
    let kitchen = user("kitchen").await?;
    assign(&kitchen, a, Some("bar")).await?;
    let session = login(&app, &kitchen).await;

    show(&app, &session, a)
        .await
        .assert_ok()
        .assert_json_path("station", "bar");
    Ok(())
}

#[laravel::test]
async fn chua_dang_nhap_bi_401(app: Application) -> laravel::Result<()> {
    let a = branch("sora-a").await?;
    app.get(format!("/auth/branches/{a}"))
        .header("Accept", "application/json")
        .await
        .assert_unauthorized()
        .assert_json_path("code", "unauthenticated");
    Ok(())
}

#[laravel::test]
async fn khong_duoc_giao_hoac_bi_go_giua_phien_bi_403(app: Application) -> laravel::Result<()> {
    let a = branch("sora-a").await?;
    let staff = user("staff").await?;
    assert_eq!(branch_scope(&staff).await?, BranchScope::Only(vec![]));
    let session = login(&app, &staff).await;
    show(&app, &session, a).await.assert_forbidden();

    assign(&staff, a, None).await?;
    show(&app, &session, a).await.assert_ok();

    db::query!("DELETE FROM user_branches WHERE user_id = {staff.id}")
        .delete()
        .await?;
    show(&app, &session, a).await.assert_forbidden();
    Ok(())
}

//! B-08: API tạm đóng / mở lại chi nhánh (BR-16: chặn khi còn phiên bàn mở).
use app::models::User;
use laravel::db;
use laravel::model::create;
use laravel::testing::TestResponse;
use laravel::testing::prelude::*;
use serde_json::json;

async fn login_as(app: &Application, role: &str) -> laravel::Result<(User, TestResponse)> {
    let user = create!(User {
        name: "Người thử",
        email: format!("{role}@sora.test"),
        password: "secret-pass",
        role: role
    })
    .await?;
    let response = app
        .post("/auth/login")
        .json(json!({"login": user.email, "password": "secret-pass"}))
        .await;
    response.assert_ok();
    Ok((user, response))
}

async fn branch(code: &str) -> laravel::Result<i64> {
    db::query!("INSERT INTO branches (code, name) VALUES ({code}, {code})")
        .insert()
        .await?;
    let row = db::query!("SELECT id FROM branches WHERE code = {code}")
        .select_one()
        .await?
        .expect("vừa tạo");
    row.try_get("id")
}

async fn set_status(branch_id: i64, status: &str) -> laravel::Result<()> {
    db::query!("UPDATE branches SET status = {status} WHERE id = {branch_id}")
        .update()
        .await?;
    Ok(())
}

async fn open_table_session(branch_id: i64) -> laravel::Result<()> {
    db::query!(
        "INSERT INTO areas (branch_id, name, name_key, sort, created_at, updated_at) \
         VALUES ({branch_id}, 'Sảnh', 'sảnh', 1, NOW(), NOW())"
    )
    .insert()
    .await?;
    let area_id = db::query!("SELECT id FROM areas WHERE branch_id = {branch_id}")
        .scalar::<i64>()
        .await?
        .expect("vừa tạo");
    db::query!(
        "INSERT INTO tables (branch_id, area_id, name, name_key, seats, qr_token, active, created_at, updated_at) \
         VALUES ({branch_id}, {area_id}, 'B01', 'b01', 4, 'tok-pause-b01-aaaaaaaaaaaa', 1, NOW(), NOW())"
    )
    .insert()
    .await?;
    let table_id = db::query!("SELECT id FROM tables WHERE branch_id = {branch_id}")
        .scalar::<i64>()
        .await?
        .expect("vừa tạo");
    db::query!(
        "INSERT INTO table_sessions (branch_id, table_id, token, status, opened_at, created_at, updated_at) \
         VALUES ({branch_id}, {table_id}, 'sess-token-1', 'open', NOW(), NOW(), NOW())"
    )
    .insert()
    .await?;
    Ok(())
}

async fn assign(user: &User, branch_id: i64) -> laravel::Result<()> {
    db::query!("INSERT INTO user_branches (user_id, branch_id) VALUES ({user.id}, {branch_id})")
        .insert()
        .await?;
    Ok(())
}

async fn pause(app: &Application, s: &TestResponse, id: i64) -> TestResponse {
    app.post(format!("/branches/{id}/pause"))
        .with_cookies_from(s)
        .header("Accept", "application/json")
        .await
}

async fn reopen(app: &Application, s: &TestResponse, id: i64) -> TestResponse {
    app.post(format!("/branches/{id}/reopen"))
        .with_cookies_from(s)
        .header("Accept", "application/json")
        .await
}

#[laravel::test]
async fn owner_tam_dong_va_mo_lai_thanh_cong(app: Application) -> laravel::Result<()> {
    let id = branch("sora-q1").await?;
    let (_, s) = login_as(&app, "owner").await?;

    pause(&app, &s, id)
        .await
        .assert_ok()
        .assert_json_path("status", "paused");
    let logs = db::query!("SELECT COUNT(*) FROM audit_logs WHERE action = 'branch.pause'")
        .scalar::<i64>()
        .await?
        .unwrap_or(0);
    assert_eq!(logs, 1);

    reopen(&app, &s, id)
        .await
        .assert_ok()
        .assert_json_path("status", "active");
    let logs = db::query!("SELECT COUNT(*) FROM audit_logs WHERE action = 'branch.reopen'")
        .scalar::<i64>()
        .await?
        .unwrap_or(0);
    assert_eq!(logs, 1);
    Ok(())
}

#[laravel::test]
async fn tam_dong_bi_chan_khi_con_phien_mo(app: Application) -> laravel::Result<()> {
    let id = branch("sora-q1").await?;
    open_table_session(id).await?;
    let (_, s) = login_as(&app, "owner").await?;

    pause(&app, &s, id).await.assert_status(409);

    let status = db::query!("SELECT status FROM branches WHERE id = {id}")
        .scalar::<String>()
        .await?
        .expect("tồn tại");
    assert_eq!(status, "active");
    Ok(())
}

#[laravel::test]
async fn khong_the_tam_dong_hoac_mo_lai_sai_trang_thai(app: Application) -> laravel::Result<()> {
    let id = branch("sora-q1").await?;
    let (_, s) = login_as(&app, "owner").await?;

    // active → không mở lại được.
    reopen(&app, &s, id).await.assert_status(409);

    pause(&app, &s, id).await.assert_ok();
    // paused → không tạm đóng lần nữa.
    pause(&app, &s, id).await.assert_status(409);

    // closed (đóng vĩnh viễn) → cả hai bị chặn.
    set_status(id, "closed").await?;
    pause(&app, &s, id).await.assert_status(409);
    reopen(&app, &s, id).await.assert_status(409);

    pause(&app, &s, 999_999).await.assert_not_found();
    reopen(&app, &s, 999_999).await.assert_not_found();
    Ok(())
}

#[laravel::test]
async fn phan_quyen_chi_owner_duoc_doi_trang_thai(app: Application) -> laravel::Result<()> {
    let a = branch("sora-a").await?;
    let (manager, ms) = login_as(&app, "manager").await?;
    assign(&manager, a).await?;
    pause(&app, &ms, a).await.assert_forbidden();

    let (_, ss) = login_as(&app, "staff").await?;
    pause(&app, &ss, a).await.assert_forbidden();

    let (_, ks) = login_as(&app, "kitchen").await?;
    reopen(&app, &ks, a).await.assert_forbidden();

    app.post(format!("/branches/{a}/pause"))
        .header("Accept", "application/json")
        .await
        .assert_unauthorized();
    Ok(())
}

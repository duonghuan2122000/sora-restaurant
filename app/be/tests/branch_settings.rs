//! B-07: cấu hình vận hành chi nhánh (cho tự gọi món, tự xác nhận, ngưỡng cảnh báo bếp).
use app::models::User;
use laravel::db;
use laravel::model::create;
use laravel::testing::TestResponse;
use laravel::testing::prelude::*;
use serde_json::{Value, json};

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

async fn assign(user: &User, branch_id: i64) -> laravel::Result<()> {
    db::query!("INSERT INTO user_branches (user_id, branch_id) VALUES ({user.id}, {branch_id})")
        .insert()
        .await?;
    Ok(())
}

async fn put(app: &Application, s: &TestResponse, id: i64, body: Value) -> TestResponse {
    app.put(format!("/branches/{id}/settings"))
        .with_cookies_from(s)
        .header("Accept", "application/json")
        .json(body)
        .await
}

async fn get(app: &Application, s: &TestResponse, id: i64) -> TestResponse {
    app.get(format!("/branches/{id}/settings"))
        .with_cookies_from(s)
        .header("Accept", "application/json")
        .await
}

fn full_body(ordering_enabled: bool, auto_confirm: bool, kitchen_alert_minutes: i64) -> Value {
    json!({
        "ordering_enabled": ordering_enabled,
        "auto_confirm": auto_confirm,
        "kitchen_alert_minutes": kitchen_alert_minutes,
    })
}

#[laravel::test]
async fn chi_nhanh_moi_co_mac_dinh_dung(app: Application) -> laravel::Result<()> {
    let id = branch("sora-q1").await?;
    let (_, s) = login_as(&app, "owner").await?;
    get(&app, &s, id)
        .await
        .assert_ok()
        .assert_json_path("ordering_enabled", true)
        .assert_json_path("auto_confirm", false)
        .assert_json_path("kitchen_alert_minutes", 15);
    Ok(())
}

#[laravel::test]
async fn owner_luu_va_doc_lai_cau_hinh(app: Application) -> laravel::Result<()> {
    let id = branch("sora-q1").await?;
    let (_, s) = login_as(&app, "owner").await?;

    put(&app, &s, id, full_body(false, true, 20))
        .await
        .assert_ok()
        .assert_json_path("ordering_enabled", false)
        .assert_json_path("auto_confirm", true)
        .assert_json_path("kitchen_alert_minutes", 20);
    get(&app, &s, id)
        .await
        .assert_ok()
        .assert_json_path("kitchen_alert_minutes", 20);

    let logs = db::query!("SELECT COUNT(*) FROM audit_logs WHERE action = 'branch.settings.update'")
        .scalar::<i64>()
        .await?
        .unwrap_or(0);
    assert_eq!(logs, 1);
    Ok(())
}

#[laravel::test]
async fn nguong_sai_bi_422_theo_truong_va_giu_nguyen(app: Application) -> laravel::Result<()> {
    let id = branch("sora-q1").await?;
    let (_, s) = login_as(&app, "owner").await?;

    for bad in [
        full_body(true, false, 0),
        full_body(true, false, -1),
        full_body(true, false, 241),
        json!({"ordering_enabled": true, "auto_confirm": false, "kitchen_alert_minutes": "20"}),
    ] {
        put(&app, &s, id, bad)
            .await
            .assert_unprocessable()
            .assert_json_path_where("errors", |e: Value| e.get("kitchen_alert_minutes").is_some());
    }

    // thiếu trường → 422
    put(&app, &s, id, json!({"ordering_enabled": true, "auto_confirm": false}))
        .await
        .assert_unprocessable();

    get(&app, &s, id).await.assert_json_path("kitchen_alert_minutes", 15);
    put(&app, &s, 999_999, full_body(true, false, 15))
        .await
        .assert_not_found();
    Ok(())
}

#[laravel::test]
async fn phan_quyen_owner_sua_manager_chi_xem_chi_nhanh_minh(app: Application) -> laravel::Result<()> {
    let (a, b) = (branch("sora-a").await?, branch("sora-b").await?);
    let (manager, ms) = login_as(&app, "manager").await?;
    assign(&manager, a).await?;
    get(&app, &ms, a).await.assert_ok();
    get(&app, &ms, b).await.assert_forbidden();
    put(&app, &ms, a, full_body(true, false, 15)).await.assert_forbidden();

    let (_, ss) = login_as(&app, "staff").await?;
    get(&app, &ss, a).await.assert_forbidden();
    put(&app, &ss, a, full_body(true, false, 15)).await.assert_forbidden();

    let (_, ks) = login_as(&app, "kitchen").await?;
    get(&app, &ks, a).await.assert_forbidden();

    app.put(format!("/branches/{a}/settings"))
        .header("Accept", "application/json")
        .json(full_body(true, false, 15))
        .await
        .assert_unauthorized();
    Ok(())
}

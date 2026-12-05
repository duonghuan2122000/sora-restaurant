//! B-06: API giờ mở cửa theo thứ + ngày nghỉ của chi nhánh.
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
    app.put(format!("/branches/{id}/hours"))
        .with_cookies_from(s)
        .header("Accept", "application/json")
        .json(body)
        .await
}

async fn get(app: &Application, s: &TestResponse, id: i64) -> TestResponse {
    app.get(format!("/branches/{id}/hours"))
        .with_cookies_from(s)
        .header("Accept", "application/json")
        .await
}

#[laravel::test]
async fn owner_luu_va_doc_lai_gio_mo_cua_va_ngay_nghi(app: Application) -> laravel::Result<()> {
    let id = branch("sora-q1").await?;
    let (_, s) = login_as(&app, "owner").await?;
    get(&app, &s, id)
        .await
        .assert_ok()
        .assert_json_path("opening_hours", Value::Null)
        .assert_json_path("open", true);

    let body = json!({
        "opening_hours": {"mon": [{"open": "17:00", "close": "22:00"}, {"open": "08:00", "close": "12:00"}],
                          "fri": [{"open": "18:00", "close": "02:00"}]},
        "holidays": ["2027-02-07", "2027-01-01", "2027-01-01"]
    });
    put(&app, &s, id, body)
        .await
        .assert_ok()
        .assert_json_path("opening_hours.mon.0.open", "08:00")
        .assert_json_path("opening_hours.tue", json!([]))
        .assert_json_path("holidays", json!(["2027-01-01", "2027-02-07"]));
    get(&app, &s, id)
        .await
        .assert_ok()
        .assert_json_path("opening_hours.fri.0.close", "02:00");

    let logs = db::query!("SELECT COUNT(*) FROM audit_logs WHERE action = 'branch.hours.update'")
        .scalar::<i64>()
        .await?
        .unwrap_or(0);
    assert_eq!(logs, 1);

    // null = quay về chưa cấu hình (mở cả ngày)
    put(&app, &s, id, json!({"opening_hours": null, "holidays": []}))
        .await
        .assert_ok()
        .assert_json_path("opening_hours", Value::Null);
    Ok(())
}

#[laravel::test]
async fn du_lieu_sai_bi_422_theo_truong_va_giu_nguyen(app: Application) -> laravel::Result<()> {
    let id = branch("sora-q1").await?;
    let (_, s) = login_as(&app, "owner").await?;
    put(
        &app,
        &s,
        id,
        json!({"opening_hours": {"mon": [{"open": "08:00", "close": "12:00"}]}}),
    )
    .await
    .assert_ok();
    for body in [
        json!({"opening_hours": {"mon": [{"open": "25:00", "close": "12:00"}]}}),
        json!({"opening_hours": {"tue": [{"open": "08:00", "close": "12:00"}, {"open": "11:00", "close": "13:00"}]}}),
        json!({"opening_hours": {"xyz": []}}),
        json!({"opening_hours": {}, "holidays": ["2027-02-30"]}),
    ] {
        put(&app, &s, id, body)
            .await
            .assert_unprocessable()
            .assert_json_path("code", "validation_failed");
    }
    put(
        &app,
        &s,
        id,
        json!({"opening_hours": {"mon": [{"open": "08:00", "close": "08:00"}]}}),
    )
    .await
    .assert_unprocessable()
    .assert_json_path_where("errors", |e: Value| e.get("opening_hours.mon").is_some());
    get(&app, &s, id)
        .await
        .assert_json_path("opening_hours.mon.0.close", "12:00");
    put(&app, &s, 999_999, json!({"holidays": []})).await.assert_not_found();
    Ok(())
}

#[laravel::test]
async fn phan_quyen_owner_sua_manager_chi_xem_chi_nhanh_minh(app: Application) -> laravel::Result<()> {
    let (a, b) = (branch("sora-a").await?, branch("sora-b").await?);
    let (manager, ms) = login_as(&app, "manager").await?;
    assign(&manager, a).await?;
    get(&app, &ms, a).await.assert_ok();
    get(&app, &ms, b).await.assert_forbidden();
    put(&app, &ms, a, json!({"holidays": []})).await.assert_forbidden();

    let (_, ss) = login_as(&app, "staff").await?;
    get(&app, &ss, a).await.assert_forbidden();
    put(&app, &ss, a, json!({"holidays": []})).await.assert_forbidden();

    app.put(format!("/branches/{a}/hours"))
        .header("Accept", "application/json")
        .json(json!({"holidays": []}))
        .await
        .assert_unauthorized();
    Ok(())
}

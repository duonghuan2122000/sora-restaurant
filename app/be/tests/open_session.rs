//! S-14: mở phiên thủ công (`POST /branches/{branch}/tables/{table}/open-session`).
use app::models::User;
use laravel::db;
use laravel::model::create;
use laravel::testing::TestResponse;
use laravel::testing::prelude::*;
use serde_json::json;

async fn id(r: laravel::Result<Option<i64>>) -> i64 {
    r.unwrap().unwrap()
}

/// Dựng chi nhánh + 1 khu + bàn B01; trả (branch, table).
async fn fixture(code: &str, active: i64) -> (i64, i64) {
    db::query!("INSERT INTO branches (code, name) VALUES ({code}, {code})")
        .insert()
        .await
        .unwrap();
    let branch = id(db::query!("SELECT id FROM branches WHERE code = {code}")
        .scalar::<i64>()
        .await)
    .await;
    db::query!("INSERT INTO areas (branch_id, name, name_key, created_at, updated_at) VALUES ({branch}, 'A', 'a', NOW(), NOW())")
        .insert().await.unwrap();
    let area = id(db::query!("SELECT id FROM areas WHERE branch_id = {branch}")
        .scalar::<i64>()
        .await)
    .await;
    let qr = format!("tok-{code}-aaaaaaaaaaaa");
    db::query!(
        "INSERT INTO tables (branch_id, area_id, name, name_key, seats, qr_token, active, created_at, updated_at) \
         VALUES ({branch}, {area}, 'B01', 'b01', 4, {qr}, {active}, NOW(), NOW())"
    )
    .insert()
    .await
    .unwrap();
    let table = id(db::query!("SELECT id FROM tables WHERE qr_token = {qr}")
        .scalar::<i64>()
        .await)
    .await;
    (branch, table)
}

async fn login(app: &Application, role: &str, branches: &[i64]) -> TestResponse {
    let email = format!("{role}@sora.test");
    let user = create!(User {
        name: "Thử",
        email: email.clone(),
        password: "secret-pass",
        role: role
    })
    .await
    .unwrap();
    for b in branches {
        db::query!("INSERT INTO user_branches (user_id, branch_id) VALUES ({user.id}, {b})")
            .insert()
            .await
            .unwrap();
    }
    let r = app
        .post("/auth/login")
        .json(json!({"login": email, "password": "secret-pass"}))
        .await;
    r.assert_ok();
    r
}

async fn open(app: &Application, s: &TestResponse, branch: i64, table: i64) -> TestResponse {
    app.post(format!("/branches/{branch}/tables/{table}/open-session"))
        .with_cookies_from(s)
        .header("Accept", "application/json")
        .await
}

#[laravel::test]
async fn mo_ban_trong_tao_phien_va_ghi_nhat_ky(app: Application) {
    let (branch, table) = fixture("s14-a", 1).await;
    let s = login(&app, "staff", &[branch]).await;
    let r = open(&app, &s, branch, table).await;
    assert_eq!(r.status().as_u16(), 201);
    assert_eq!(r.json()["status"], "open");
    assert_eq!(r.json()["table_name"], "B01");
    let sid = r.json()["id"].as_i64().unwrap();
    let logs = id(
        db::query!("SELECT COUNT(*) FROM audit_logs WHERE action = 'session.open' AND entity_id = {sid}")
            .scalar::<i64>()
            .await,
    )
    .await;
    assert_eq!(logs, 1);
    // Mở lần hai: bàn đã có khách.
    let r = open(&app, &s, branch, table).await;
    assert_eq!(r.status().as_u16(), 409);
    assert_eq!(r.json()["code"], "table_has_open_session");
}

#[laravel::test]
async fn ban_tat_409_ban_la_404_chi_nhanh_khac_403(app: Application) {
    let (branch, off) = fixture("s14-b", 0).await;
    let (other, foreign) = fixture("s14-c", 1).await;
    let s = login(&app, "manager", &[branch]).await;
    let r = open(&app, &s, branch, off).await;
    assert_eq!(r.status().as_u16(), 409);
    assert_eq!(r.json()["code"], "table_inactive");
    assert_eq!(open(&app, &s, branch, foreign).await.status().as_u16(), 404);
    assert_eq!(open(&app, &s, other, foreign).await.status().as_u16(), 403);
}

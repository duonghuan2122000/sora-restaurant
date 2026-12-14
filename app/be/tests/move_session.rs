//! S-16: chuyển bàn (`POST /branches/{branch}/sessions/{id}/move`).
use app::models::User;
use laravel::db;
use laravel::model::create;
use laravel::testing::TestResponse;
use laravel::testing::prelude::*;
use serde_json::json;

async fn one(sql_id: laravel::Result<Option<i64>>) -> i64 {
    sql_id.unwrap().unwrap()
}

/// Dựng chi nhánh + phiên mở + 1 lượt chờ có 1 món; trả (branch, batch, item_row).
async fn fixture(code: &str) -> (i64, i64, i64) {
    db::query!("INSERT INTO branches (code, name) VALUES ({code}, {code})")
        .insert()
        .await
        .unwrap();
    let branch = one(db::query!("SELECT id FROM branches WHERE code = {code}")
        .scalar::<i64>()
        .await)
    .await;
    db::query!("INSERT INTO areas (branch_id, name, name_key, created_at, updated_at) VALUES ({branch}, 'A', 'a', NOW(), NOW())")
        .insert().await.unwrap();
    let area = one(db::query!("SELECT id FROM areas WHERE branch_id = {branch}")
        .scalar::<i64>()
        .await)
    .await;
    let qr = format!("tok-{code}-aaaaaaaaaaaa");
    db::query!(
        "INSERT INTO tables (branch_id, area_id, name, name_key, seats, qr_token, active, created_at, updated_at) \
         VALUES ({branch}, {area}, 'B01', 'b01', 4, {qr}, 1, NOW(), NOW())"
    )
    .insert()
    .await
    .unwrap();
    let table = one(db::query!("SELECT id FROM tables WHERE qr_token = {qr}")
        .scalar::<i64>()
        .await)
    .await;
    let token = format!("sess-{code}-token-aaaaaaaaaaaa");
    db::query!(
        "INSERT INTO table_sessions (branch_id, table_id, token, status, opened_at, created_at, updated_at) \
         VALUES ({branch}, {table}, {token}, 'open', NOW(), NOW(), NOW())"
    )
    .insert()
    .await
    .unwrap();
    let session = one(db::query!("SELECT id FROM table_sessions WHERE token = {token}")
        .scalar::<i64>()
        .await)
    .await;
    db::query!("INSERT INTO categories (name, name_key, created_at, updated_at) VALUES ({code}, {code}, NOW(), NOW())")
        .insert()
        .await
        .unwrap();
    let cat = one(db::query!("SELECT id FROM categories WHERE name_key = {code}")
        .scalar::<i64>()
        .await)
    .await;
    db::query!("INSERT INTO menu_items (category_id, name, name_key, price, created_at, updated_at) VALUES ({cat}, {code}, {code}, 1000, NOW(), NOW())")
        .insert().await.unwrap();
    let item = one(db::query!("SELECT id FROM menu_items WHERE name_key = {code}")
        .scalar::<i64>()
        .await)
    .await;
    let key = format!("key-{code}");
    db::query!("INSERT INTO order_batches (session_id, idempotency_key, created_at, updated_at) VALUES ({session}, {key}, NOW(), NOW())")
        .insert().await.unwrap();
    let batch = one(db::query!("SELECT id FROM order_batches WHERE idempotency_key = {key}")
        .scalar::<i64>()
        .await)
    .await;
    db::query!(
        "INSERT INTO order_items (batch_id, item_id, item_name_snapshot, unit_price_snapshot, qty, line_total, \
         created_at, updated_at) VALUES ({batch}, {item}, 'Phở', 1000, 2, 2000, NOW(), NOW())"
    )
    .insert()
    .await
    .unwrap();
    (branch, batch, session)
}

async fn login(app: &Application, role: &str, branches: &[i64]) -> (TestResponse, i64) {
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
    (r, user.id)
}

async fn mv(app: &Application, s: &TestResponse, branch: i64, session: i64, body: serde_json::Value) -> TestResponse {
    app.post(format!("/branches/{branch}/sessions/{session}/move"))
        .with_cookies_from(s)
        .header("Accept", "application/json")
        .json(body)
        .await
}

async fn new_table(branch: i64, name: &str, active: i64) -> i64 {
    let area = one(db::query!("SELECT id FROM areas WHERE branch_id = {branch}")
        .scalar::<i64>()
        .await)
    .await;
    let key = name.to_lowercase();
    let qr = format!("qr-{branch}-{key}-aaaaaaaaaaaaaaaa");
    db::query!(
        "INSERT INTO tables (branch_id, area_id, name, name_key, seats, qr_token, active, created_at, updated_at) \
         VALUES ({branch}, {area}, {name}, {key}, 4, {qr}, {active}, NOW(), NOW())"
    )
    .insert()
    .await
    .unwrap();
    one(db::query!("SELECT id FROM tables WHERE qr_token = {qr}")
        .scalar::<i64>()
        .await)
    .await
}

#[laravel::test]
async fn chuyen_sang_ban_trong_giu_nguyen_phien_va_ghi_nhat_ky(app: Application) {
    let (branch, _, session) = fixture("s16-a").await;
    let target = new_table(branch, "B02", 1).await;
    let (s, _) = login(&app, "staff", &[branch]).await;
    let r = mv(&app, &s, branch, session, json!({"table_id": target})).await;
    r.assert_ok();
    assert_eq!(r.json()["table_name"], "B02");
    assert_eq!(r.json()["id"], session);
    let logs = one(db::query!(
        "SELECT COUNT(*) FROM audit_logs WHERE action = 'session.move' AND entity_id = {session}"
    )
    .scalar::<i64>()
    .await)
    .await;
    assert_eq!(logs, 1);
}

#[laravel::test]
async fn ban_dich_co_khach_hoac_phien_dong_thi_409(app: Application) {
    let (branch, _, session) = fixture("s16-b").await;
    let (s, _) = login(&app, "staff", &[branch]).await;
    let same = one(db::query!("SELECT table_id FROM table_sessions WHERE id = {session}")
        .scalar::<i64>()
        .await)
    .await;
    let r = mv(&app, &s, branch, session, json!({"table_id": same})).await;
    assert_eq!(r.status().as_u16(), 409);
    assert_eq!(r.json()["code"], "table_has_open_session");
    let target = new_table(branch, "B02", 1).await;
    db::query!("UPDATE table_sessions SET status = 'closed', closed_at = NOW() WHERE id = {session}")
        .update()
        .await
        .unwrap();
    let r = mv(&app, &s, branch, session, json!({"table_id": target})).await;
    assert_eq!(r.status().as_u16(), 409);
    assert_eq!(r.json()["code"], "session_closed");
}

#[laravel::test]
async fn ban_khac_chi_nhanh_hoac_tat_hoac_thieu_thi_422(app: Application) {
    let (branch, _, session) = fixture("s16-c").await;
    let other = fixture("s16-d").await.0;
    let foreign = new_table(other, "B09", 1).await;
    let off = new_table(branch, "B03", 0).await;
    let (s, _) = login(&app, "manager", &[branch]).await;
    for body in [json!({"table_id": foreign}), json!({"table_id": off}), json!({})] {
        assert_eq!(mv(&app, &s, branch, session, body).await.status().as_u16(), 422);
    }
}

#[laravel::test]
async fn chi_nhanh_khac_bi_chan(app: Application) {
    let (branch, _, session) = fixture("s16-e").await;
    let other = fixture("s16-f").await.0;
    let (s, _) = login(&app, "staff", &[other]).await;
    assert_eq!(
        mv(&app, &s, branch, session, json!({"table_id": 1}))
            .await
            .status()
            .as_u16(),
        403
    );
}

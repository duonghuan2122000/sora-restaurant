//! S-08: mở lại phiên bàn trong 10 phút (`/branches/{branch}/sessions/{id}/reopen`).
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

async fn reopen(app: &Application, s: &TestResponse, branch: i64, session: i64) -> TestResponse {
    app.post(format!("/branches/{branch}/sessions/{session}/reopen"))
        .with_cookies_from(s)
        .header("Accept", "application/json")
        .await
}

async fn close_now(session: i64, minutes_ago: i64) {
    db::query!(
        "UPDATE table_sessions SET status = 'closed', closed_at = NOW() - INTERVAL {minutes_ago} MINUTE WHERE id = {session}"
    )
    .update()
    .await
    .unwrap();
}

#[laravel::test]
async fn mo_lai_trong_10_phut_va_ghi_nhat_ky(app: Application) {
    let (branch, _, session) = fixture("s08-a").await;
    close_now(session, 3).await;
    let (s, uid) = login(&app, "manager", &[branch]).await;
    let r = reopen(&app, &s, branch, session).await;
    r.assert_ok();
    assert_eq!(r.json()["status"], "open");
    let logs = db::query!(
        "SELECT COUNT(*) FROM audit_logs WHERE action = 'session.reopen' AND entity_id = {session} AND user_id = {uid}"
    )
    .scalar::<i64>()
    .await
    .unwrap()
    .unwrap();
    assert_eq!(logs, 1);
    // Đang mở → 409 session_not_closed.
    assert_eq!(
        reopen(&app, &s, branch, session).await.json()["code"],
        "session_not_closed"
    );
}

#[laravel::test]
async fn qua_10_phut_409(app: Application) {
    let (branch, _, session) = fixture("s08-b").await;
    close_now(session, 11).await;
    let (s, _) = login(&app, "owner", &[]).await;
    let r = reopen(&app, &s, branch, session).await;
    assert_eq!(r.status().as_u16(), 409);
    assert_eq!(r.json()["code"], "reopen_window_expired");
}

#[laravel::test]
async fn staff_bi_chan_va_ban_dang_co_phien_mo_409(app: Application) {
    let (branch, _, session) = fixture("s08-c").await;
    close_now(session, 1).await;
    let (staff, _) = login(&app, "staff", &[branch]).await;
    assert_eq!(reopen(&app, &staff, branch, session).await.status().as_u16(), 403);
    db::query!(
        "INSERT INTO table_sessions (branch_id, table_id, token, status, opened_at, created_at, updated_at) \
         SELECT branch_id, table_id, 'sess-s08-c-other-aaaaaaaa', 'open', NOW(), NOW(), NOW() FROM table_sessions WHERE id = {session}"
    )
    .insert()
    .await
    .unwrap();
    let (m, _) = login(&app, "manager", &[branch]).await;
    assert_eq!(
        reopen(&app, &m, branch, session).await.json()["code"],
        "table_has_open_session"
    );
}

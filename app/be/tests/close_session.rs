//! S-07: danh sách phiên bàn + đóng bàn (`/branches/{branch}/sessions`).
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

async fn close(app: &Application, s: &TestResponse, branch: i64, session: i64, q: &str) -> TestResponse {
    app.post(format!("/branches/{branch}/sessions/{session}/close{q}"))
        .with_cookies_from(s)
        .header("Accept", "application/json")
        .await
}

async fn count(sql: laravel::Result<Option<i64>>) -> i64 {
    sql.unwrap().unwrap()
}

#[laravel::test]
async fn con_mon_cho_thi_409_va_khong_doi_trang_thai(app: Application) {
    let (branch, _, session) = fixture("s07-a").await;
    let (s, _) = login(&app, "staff", &[branch]).await;
    let list = app
        .get(format!("/branches/{branch}/sessions"))
        .with_cookies_from(&s)
        .header("Accept", "application/json")
        .await;
    list.assert_ok();
    assert_eq!(list.json()[0]["table_name"], "B01");
    let r = close(&app, &s, branch, session, "").await;
    assert_eq!(r.status().as_u16(), 409);
    assert_eq!(r.json()["code"], "session_has_pending_items");
    let st = db::query!("SELECT status FROM table_sessions WHERE id = {session}")
        .scalar::<String>()
        .await
        .unwrap();
    assert_eq!(st.as_deref(), Some("open"));
}

#[laravel::test]
async fn dong_ban_tinh_tong_mon_da_phuc_vu_va_ghi_nhat_ky(app: Application) {
    let (branch, batch, session) = fixture("s07-b").await;
    db::query!("UPDATE order_items SET status = 'served' WHERE batch_id = {batch}")
        .update()
        .await
        .unwrap();
    let (s, uid) = login(&app, "staff", &[branch]).await;
    let r = close(&app, &s, branch, session, "").await;
    r.assert_ok();
    assert_eq!(r.json()["status"], "closed");
    assert_eq!(r.json()["items_total"], 2000);
    let by = db::query!("SELECT closed_by FROM table_sessions WHERE id = {session}")
        .scalar::<i64>()
        .await
        .unwrap();
    assert_eq!(by, Some(uid));
    let logs = count(
        db::query!("SELECT COUNT(*) FROM audit_logs WHERE action = 'session.close' AND entity_id = {session}")
            .scalar::<i64>()
            .await,
    )
    .await;
    assert_eq!(logs, 1);
    // Đóng lần hai → 409.
    assert_eq!(close(&app, &s, branch, session, "").await.status().as_u16(), 409);
}

#[laravel::test]
async fn force_dong_ban_huy_mon_dang_lam(app: Application) {
    let (branch, batch, session) = fixture("s07-c").await;
    let (s, _) = login(&app, "manager", &[branch]).await;
    let r = close(&app, &s, branch, session, "?force=true").await;
    r.assert_ok();
    assert_eq!(r.json()["items_total"], 0);
    let st = db::query!("SELECT status FROM order_items WHERE batch_id = {batch}")
        .scalar::<String>()
        .await
        .unwrap();
    assert_eq!(st.as_deref(), Some("cancelled"));
}

#[laravel::test]
async fn chi_nhanh_khac_va_bep_bi_chan(app: Application) {
    let (branch, _, session) = fixture("s07-d").await;
    let other = fixture("s07-e").await.0;
    let (s, _) = login(&app, "staff", &[other]).await;
    assert_eq!(close(&app, &s, branch, session, "").await.status().as_u16(), 403);
}

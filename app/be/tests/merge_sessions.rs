//! S-18: gộp bàn (`POST /branches/{branch}/sessions/{id}/merge`).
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
    app.post(format!("/branches/{branch}/sessions/{session}/merge"))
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

/// Mở phiên thứ hai cho bàn mới, trả (session_id, qr_token).
async fn second_session(branch: i64, name: &str) -> (i64, String) {
    let table = new_table(branch, name, 1).await;
    let token = format!("sess-{branch}-{name}-aaaaaaaaaaaaaaaa");
    db::query!(
        "INSERT INTO table_sessions (branch_id, table_id, token, status, opened_at, created_at, updated_at) \
         VALUES ({branch}, {table}, {token}, 'open', NOW(), NOW(), NOW())"
    )
    .insert()
    .await
    .unwrap();
    let id = one(db::query!("SELECT id FROM table_sessions WHERE token = {token}")
        .scalar::<i64>()
        .await)
    .await;
    let qr = one(db::query!("SELECT COUNT(*) FROM tables WHERE id = {table}")
        .scalar::<i64>()
        .await)
    .await;
    assert_eq!(qr, 1);
    (id, format!("qr-{branch}-{}-aaaaaaaaaaaaaaaa", name.to_lowercase()))
}

#[laravel::test]
async fn gop_chuyen_mon_dong_phien_nguon_va_qr_vao_phien_dich(app: Application) {
    let (branch, batch, target) = fixture("s18-a").await;
    let (source, qr) = second_session(branch, "B02").await;
    db::query!("UPDATE order_batches SET session_id = {source} WHERE id = {batch}")
        .update()
        .await
        .unwrap();
    let (s, _) = login(&app, "staff", &[branch]).await;
    let r = mv(&app, &s, branch, target, json!({"source_session_id": source})).await;
    r.assert_ok();
    assert_eq!(r.json()["id"], target);
    let moved = one(db::query!("SELECT session_id FROM order_batches WHERE id = {batch}")
        .scalar::<i64>()
        .await)
    .await;
    assert_eq!(moved, target);
    let st = db::query!("SELECT status FROM table_sessions WHERE id = {source}")
        .scalar::<String>()
        .await
        .unwrap()
        .unwrap();
    assert_eq!(st, "closed");
    // QR bàn nguồn vào phiên đích, không mở phiên mới.
    let scan = app.post(format!("/api/customer/scan/{qr}")).await;
    scan.assert_ok();
    let open = one(
        db::query!("SELECT COUNT(*) FROM table_sessions WHERE branch_id = {branch} AND status = 'open'")
            .scalar::<i64>()
            .await,
    )
    .await;
    assert_eq!(open, 1);
    let logs = one(db::query!(
        "SELECT COUNT(*) FROM audit_logs WHERE action = 'session.merge' AND entity_id = {target}"
    )
    .scalar::<i64>()
    .await)
    .await;
    assert_eq!(logs, 1);
}

#[laravel::test]
async fn gop_sai_dieu_kien_thi_422_hoac_409(app: Application) {
    let (branch, _, target) = fixture("s18-b").await;
    let (other_branch, _, foreign) = fixture("s18-c").await;
    let (closed, _) = second_session(branch, "B03").await;
    db::query!("UPDATE table_sessions SET status = 'closed', closed_at = NOW() WHERE id = {closed}")
        .update()
        .await
        .unwrap();
    let (s, _) = login(&app, "manager", &[branch]).await;
    for body in [
        json!({}),
        json!({"source_session_id": target}),
        json!({"source_session_id": foreign}),
    ] {
        assert_eq!(mv(&app, &s, branch, target, body).await.status().as_u16(), 422);
    }
    let r = mv(&app, &s, branch, target, json!({"source_session_id": closed})).await;
    assert_eq!(r.status().as_u16(), 409);
    assert_eq!(r.json()["code"], "session_closed");
    let _ = other_branch;
}

#[laravel::test]
async fn chi_nhanh_khac_bi_chan(app: Application) {
    let (branch, _, target) = fixture("s18-d").await;
    let other = fixture("s18-e").await.0;
    let (s, _) = login(&app, "staff", &[other]).await;
    assert_eq!(
        mv(&app, &s, branch, target, json!({"source_session_id": 1}))
            .await
            .status()
            .as_u16(),
        403
    );
}

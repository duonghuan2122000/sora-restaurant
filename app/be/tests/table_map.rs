//! S-12: sơ đồ bàn `/branches/{branch}/table-map`.
use app::models::User;
use laravel::db;
use laravel::model::create;
use laravel::testing::TestResponse;
use laravel::testing::prelude::*;
use serde_json::json;

async fn id(q: laravel::Result<Option<i64>>) -> i64 {
    q.unwrap().unwrap()
}

/// Chi nhánh + 1 khu vực + bàn B01 (có phiên mở, 1 lượt chờ 2 món) + B02 (trống); trả (branch, session).
async fn fixture(code: &str) -> (i64, i64) {
    db::query!("INSERT INTO branches (code, name) VALUES ({code}, {code})")
        .insert()
        .await
        .unwrap();
    let branch = id(db::query!("SELECT id FROM branches WHERE code = {code}")
        .scalar::<i64>()
        .await)
    .await;
    db::query!("INSERT INTO areas (branch_id, name, name_key, created_at, updated_at) VALUES ({branch}, 'Sảnh', 'sảnh', NOW(), NOW())")
        .insert().await.unwrap();
    let area = id(db::query!("SELECT id FROM areas WHERE branch_id = {branch}")
        .scalar::<i64>()
        .await)
    .await;
    for n in ["B01", "B02"] {
        let key = n.to_lowercase();
        let qr = format!("tok-{code}-{key}-aaaaaaaaaa");
        db::query!(
            "INSERT INTO tables (branch_id, area_id, name, name_key, seats, qr_token, active, created_at, updated_at) \
             VALUES ({branch}, {area}, {n}, {key}, 4, {qr}, 1, NOW(), NOW())"
        )
        .insert()
        .await
        .unwrap();
    }
    let table = id(
        db::query!("SELECT id FROM tables WHERE branch_id = {branch} AND name = 'B01'")
            .scalar::<i64>()
            .await,
    )
    .await;
    let token = format!("sess-{code}-token-aaaaaaaaaaaa");
    db::query!(
        "INSERT INTO table_sessions (branch_id, table_id, token, status, opened_at, created_at, updated_at) \
         VALUES ({branch}, {table}, {token}, 'open', NOW() - INTERVAL 30 MINUTE, NOW(), NOW())"
    )
    .insert()
    .await
    .unwrap();
    let session = id(db::query!("SELECT id FROM table_sessions WHERE token = {token}")
        .scalar::<i64>()
        .await)
    .await;
    db::query!("INSERT INTO categories (name, name_key, created_at, updated_at) VALUES ({code}, {code}, NOW(), NOW())")
        .insert()
        .await
        .unwrap();
    let cat = id(db::query!("SELECT id FROM categories WHERE name_key = {code}")
        .scalar::<i64>()
        .await)
    .await;
    db::query!("INSERT INTO menu_items (category_id, name, name_key, price, created_at, updated_at) VALUES ({cat}, {code}, {code}, 1000, NOW(), NOW())")
        .insert().await.unwrap();
    let item = id(db::query!("SELECT id FROM menu_items WHERE name_key = {code}")
        .scalar::<i64>()
        .await)
    .await;
    let key = format!("key-{code}");
    db::query!("INSERT INTO order_batches (session_id, idempotency_key, created_at, updated_at) VALUES ({session}, {key}, NOW(), NOW())")
        .insert().await.unwrap();
    let batch = id(db::query!("SELECT id FROM order_batches WHERE idempotency_key = {key}")
        .scalar::<i64>()
        .await)
    .await;
    db::query!(
        "INSERT INTO order_items (batch_id, item_id, item_name_snapshot, unit_price_snapshot, qty, line_total, \
         created_at, updated_at) VALUES ({batch}, {item}, 'Phở', 1000, 2, 2000, NOW(), NOW()), \
         ({batch}, {item}, 'Hủy', 1000, 5, 5000, NOW(), NOW())"
    )
    .insert()
    .await
    .unwrap();
    db::query!("UPDATE order_items SET status = 'cancelled' WHERE batch_id = {batch} AND qty = 5")
        .update()
        .await
        .unwrap();
    (branch, session)
}

async fn get_map(app: &Application, role: &str, branch: i64, member: i64) -> TestResponse {
    let email = format!("{role}{member}@sora.test");
    let user = create!(User {
        name: "Thử",
        email: email.clone(),
        password: "secret-pass",
        role: role
    })
    .await
    .unwrap();
    db::query!("INSERT INTO user_branches (user_id, branch_id) VALUES ({user.id}, {member})")
        .insert()
        .await
        .unwrap();
    let s = app
        .post("/auth/login")
        .json(json!({"login": email, "password": "secret-pass"}))
        .await;
    s.assert_ok();
    app.get(format!("/branches/{branch}/table-map"))
        .with_cookies_from(&s)
        .header("Accept", "application/json")
        .await
}

#[laravel::test]
async fn so_do_ban_trang_thai_thoi_gian_ngoi_tong_mon(app: Application) {
    let (branch, session) = fixture("s12-a").await;
    let r = get_map(&app, "staff", branch, branch).await;
    r.assert_ok();
    let t = &r.json()[0]["tables"];
    assert_eq!(r.json()[0]["name"], "Sảnh");
    assert_eq!(t[0]["name"], "B01");
    assert_eq!(t[0]["status"], "pending_confirm");
    assert_eq!(t[0]["items_count"], 2);
    assert!(t[0]["seated_minutes"].as_i64().unwrap() >= 29);
    assert_eq!(t[1]["status"], "empty");
    assert!(t[1]["session_id"].is_null());

    db::query!("UPDATE order_batches SET status = 'confirmed' WHERE session_id = {session}")
        .update()
        .await
        .unwrap();
    db::query!("INSERT INTO service_requests (session_id, type, created_at, updated_at) VALUES ({session}, 'call_staff', NOW(), NOW())")
        .insert().await.unwrap();
    let r = get_map(&app, "manager", branch, branch).await;
    assert_eq!(r.json()[0]["tables"][0]["status"], "calling");
    db::query!("UPDATE service_requests SET status = 'resolved' WHERE session_id = {session}")
        .update()
        .await
        .unwrap();
    let r = get_map(&app, "owner", branch, branch).await;
    assert_eq!(r.json()[0]["tables"][0]["status"], "occupied");
}

#[laravel::test]
async fn chi_nhanh_khac_va_bep_bi_chan(app: Application) {
    let (branch, _) = fixture("s12-b").await;
    let (other, _) = fixture("s12-c").await;
    assert_eq!(get_map(&app, "staff", branch, other).await.status().as_u16(), 403);
    assert_eq!(get_map(&app, "kitchen", branch, branch).await.status().as_u16(), 403);
}

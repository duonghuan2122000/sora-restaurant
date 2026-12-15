//! K-01: món cần làm theo trạm (`GET /branches/{branch}/kitchen/items`).
use app::models::User;
use laravel::db;
use laravel::model::create;
use laravel::testing::TestResponse;
use laravel::testing::prelude::*;
use serde_json::json;

async fn id(q: laravel::Result<Option<i64>>) -> i64 {
    q.unwrap().unwrap()
}

/// Chi nhánh + phiên mở + lượt có 3 món `cooking`: Gà (kitchen, mới), Phở (kitchen, cũ), Bia (bar). Trả branch.
async fn fixture(code: &str) -> i64 {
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
         VALUES ({branch}, {area}, 'B01', 'b01', 4, {qr}, 1, NOW(), NOW())"
    )
    .insert()
    .await
    .unwrap();
    let table = id(db::query!("SELECT id FROM tables WHERE qr_token = {qr}")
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
    let key = format!("key-{code}");
    db::query!("INSERT INTO order_batches (session_id, idempotency_key, created_at, updated_at) VALUES ({session}, {key}, NOW(), NOW())")
        .insert().await.unwrap();
    let batch = id(db::query!("SELECT id FROM order_batches WHERE idempotency_key = {key}")
        .scalar::<i64>()
        .await)
    .await;
    for (name, station, at) in [
        ("Gà", "kitchen", "2026-01-01 10:05:00"),
        ("Phở", "kitchen", "2026-01-01 10:00:00"),
        ("Bia", "bar", "2026-01-01 10:01:00"),
    ] {
        let nk = format!("{code}-{name}");
        db::query!("INSERT INTO menu_items (category_id, name, name_key, price, station, created_at, updated_at) VALUES ({cat}, {name}, {nk}, 1000, {station}, NOW(), NOW())")
            .insert().await.unwrap();
        let item = id(db::query!("SELECT id FROM menu_items WHERE name_key = {nk}")
            .scalar::<i64>()
            .await)
        .await;
        db::query!(
            "INSERT INTO order_items (batch_id, item_id, item_name_snapshot, unit_price_snapshot, qty, line_total, status, \
             cooking_at, created_at, updated_at) VALUES ({batch}, {item}, {name}, 1000, 1, 1000, 'cooking', {at}, NOW(), NOW())"
        ).insert().await.unwrap();
    }
    branch
}

async fn login(app: &Application, role: &str, branches: &[i64], station: Option<&str>) -> TestResponse {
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
        db::query!("INSERT INTO user_branches (user_id, branch_id, station) VALUES ({user.id}, {b}, {station})")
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

async fn list(app: &Application, s: &TestResponse, branch: i64, qs: &str) -> TestResponse {
    app.get(format!("/branches/{branch}/kitchen/items{qs}"))
        .with_cookies_from(s)
        .header("Accept", "application/json")
        .await
}

#[laravel::test]
async fn bep_chi_thay_mon_cua_tram_minh_cu_nhat_truoc(app: Application) {
    let branch = fixture("k01-a").await;
    let s = login(&app, "kitchen", &[branch], Some("kitchen")).await;
    // ?station=bar bị bỏ qua với Kitchen.
    let r = list(&app, &s, branch, "?station=bar").await;
    r.assert_ok();
    let j = r.json();
    let names: Vec<_> = j
        .as_array()
        .unwrap()
        .iter()
        .map(|i| i["name"].as_str().unwrap().to_owned())
        .collect();
    assert_eq!(names, ["Phở", "Gà"]);
}

#[laravel::test]
async fn manager_phai_chon_tram_hop_le(app: Application) {
    let branch = fixture("k01-b").await;
    let s = login(&app, "manager", &[branch], None).await;
    assert_eq!(list(&app, &s, branch, "").await.status().as_u16(), 422);
    assert_eq!(list(&app, &s, branch, "?station=xx").await.status().as_u16(), 422);
    let r = list(&app, &s, branch, "?station=bar").await;
    r.assert_ok();
    assert_eq!(r.json()[0]["name"], "Bia");
}

#[laravel::test]
async fn bep_chi_nhanh_khac_va_staff_bi_chan(app: Application) {
    let branch = fixture("k01-c").await;
    let other = fixture("k01-d").await;
    let s = login(&app, "kitchen", &[other], Some("kitchen")).await;
    assert_eq!(list(&app, &s, branch, "").await.status().as_u16(), 403);
    let st = login(&app, "staff", &[branch], None).await;
    assert_eq!(list(&app, &st, branch, "").await.status().as_u16(), 403);
}

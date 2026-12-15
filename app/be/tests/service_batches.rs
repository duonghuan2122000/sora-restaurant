//! S-01: lượt gọi chờ xác nhận + xác nhận (`/branches/{branch}/order-batches`).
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

async fn confirm(app: &Application, s: &TestResponse, branch: i64, batch: i64) -> TestResponse {
    app.post(format!("/branches/{branch}/order-batches/{batch}/confirm"))
        .with_cookies_from(s)
        .header("Accept", "application/json")
        .await
}

#[laravel::test]
async fn xac_nhan_chuyen_mon_sang_dang_lam_va_ghi_nguoi_xac_nhan(app: Application) {
    let (branch, batch, _) = fixture("s01-a").await;
    let (s, uid) = login(&app, "staff", &[branch]).await;
    let list = app
        .get(format!("/branches/{branch}/order-batches/pending"))
        .with_cookies_from(&s)
        .header("Accept", "application/json")
        .await;
    list.assert_ok();
    assert_eq!(list.json()[0]["items"][0]["name"], "Phở");

    confirm(&app, &s, branch, batch).await.assert_ok();
    let by = db::query!("SELECT confirmed_by FROM order_batches WHERE id = {batch}")
        .scalar::<i64>()
        .await
        .unwrap();
    assert_eq!(by, Some(uid));
    let st = db::query!("SELECT status FROM order_items WHERE batch_id = {batch}")
        .scalar::<String>()
        .await
        .unwrap();
    assert_eq!(st.as_deref(), Some("cooking"));
    // Xác nhận lần hai → 409; không còn trong danh sách chờ.
    assert_eq!(confirm(&app, &s, branch, batch).await.status().as_u16(), 409);
}

#[laravel::test]
async fn nhan_vien_chi_nhanh_khac_bi_chan(app: Application) {
    let (branch, batch, _) = fixture("s01-b").await;
    let other = fixture("s01-c").await.0;
    let (s, _) = login(&app, "staff", &[other]).await;
    assert_eq!(confirm(&app, &s, branch, batch).await.status().as_u16(), 403);
}

#[laravel::test]
async fn bep_khong_duoc_xac_nhan(app: Application) {
    let (branch, batch, _) = fixture("s01-d").await;
    let (s, _) = login(&app, "kitchen", &[branch]).await;
    assert_eq!(confirm(&app, &s, branch, batch).await.status().as_u16(), 403);
}

async fn patch(app: &Application, s: &TestResponse, branch: i64, batch: i64, body: serde_json::Value) -> TestResponse {
    app.patch(format!("/branches/{branch}/order-batches/{batch}"))
        .with_cookies_from(s)
        .header("Accept", "application/json")
        .json(body)
        .await
}

#[laravel::test]
async fn sua_luot_cho_xac_nhan_bot_mon_sua_ghi_chu(app: Application) {
    let (branch, batch, _) = fixture("s03-a").await;
    let (s, _) = login(&app, "staff", &[branch]).await;
    let item = db::query!("SELECT id FROM order_items WHERE batch_id = {batch}")
        .scalar::<i64>()
        .await
        .unwrap()
        .unwrap();
    // Tăng số lượng bị từ chối.
    let r = patch(&app, &s, branch, batch, json!({"items": [{"id": item, "qty": 3}]})).await;
    assert_eq!(r.status().as_u16(), 422);
    // Bớt 2 → 1 và sửa ghi chú.
    let r = patch(
        &app,
        &s,
        branch,
        batch,
        json!({"note": " ít cay ", "items": [{"id": item, "qty": 1, "note": "không hành"}]}),
    )
    .await;
    r.assert_ok();
    assert_eq!(r.json()["items"][0]["qty"], 1);
    assert_eq!(r.json()["items"][0]["line_total"], 1000);
    assert_eq!(r.json()["note"], "ít cay");
    // Bỏ hết món → 422 và không đổi gì.
    let r = patch(&app, &s, branch, batch, json!({"items": [{"id": item, "qty": 0}]})).await;
    assert_eq!(r.status().as_u16(), 422);
    let q = db::query!("SELECT qty FROM order_items WHERE id = {item}")
        .scalar::<i64>()
        .await
        .unwrap();
    assert_eq!(q, Some(1));
    // Đã xác nhận → 409.
    confirm(&app, &s, branch, batch).await.assert_ok();
    let r = patch(&app, &s, branch, batch, json!({"note": "x"})).await;
    assert_eq!(r.status().as_u16(), 409);
}

#[laravel::test]
async fn bep_va_chi_nhanh_khac_khong_sua_duoc_luot(app: Application) {
    let (branch, batch, _) = fixture("s03-b").await;
    let other = fixture("s03-c").await.0;
    let (k, _) = login(&app, "kitchen", &[branch]).await;
    assert_eq!(
        patch(&app, &k, branch, batch, json!({"note": "x"}))
            .await
            .status()
            .as_u16(),
        403
    );
    let (s, _) = login(&app, "staff", &[other]).await;
    assert_eq!(
        patch(&app, &s, branch, batch, json!({"note": "x"}))
            .await
            .status()
            .as_u16(),
        403
    );
}

//! K-01: món cần làm theo trạm (`GET /branches/{branch}/kitchen/items`).
use app::events::ReadyItemsChanged;
use app::models::User;
use laravel::broadcast;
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

// ---- K-03: chuyển Đang làm ↔ Sẵn sàng ----

async fn item(branch: i64, name: &str) -> i64 {
    id(db::query!(
        "SELECT i.id FROM order_items i JOIN order_batches b ON b.id = i.batch_id \
         JOIN table_sessions s ON s.id = b.session_id WHERE s.branch_id = {branch} AND i.item_name_snapshot = {name}"
    )
    .scalar::<i64>()
    .await)
    .await
}

async fn status(item: i64) -> String {
    db::query!("SELECT status FROM order_items WHERE id = {item}")
        .scalar::<String>()
        .await
        .unwrap()
        .unwrap()
}

async fn post(app: &Application, s: &TestResponse, path: String, body: serde_json::Value) -> TestResponse {
    app.post(path)
        .with_cookies_from(s)
        .header("Accept", "application/json")
        .json(body)
        .await
}

#[laravel::test]
async fn san_sang_mot_mon_roi_hoan_tac(app: Application) {
    let branch = fixture("k03-a").await;
    let s = login(&app, "kitchen", &[branch], Some("kitchen")).await;
    let pho = item(branch, "Phở").await;
    let r = post(
        &app,
        &s,
        format!("/branches/{branch}/kitchen/items/{pho}/ready"),
        json!({}),
    )
    .await;
    r.assert_ok();
    assert_eq!(r.json()["status"], "ready");
    assert_eq!(status(pho).await, "ready");
    // Đã sẵn sàng thì không bấm lại được và biến khỏi danh sách bếp.
    let again = post(
        &app,
        &s,
        format!("/branches/{branch}/kitchen/items/{pho}/ready"),
        json!({}),
    )
    .await;
    assert_eq!(again.status().as_u16(), 409);
    assert_eq!(list(&app, &s, branch, "").await.json().as_array().unwrap().len(), 1);
    let u = post(
        &app,
        &s,
        format!("/branches/{branch}/kitchen/items/undo"),
        json!({"ids": [pho]}),
    )
    .await;
    u.assert_ok();
    assert_eq!(status(pho).await, "cooking");
    let u2 = post(
        &app,
        &s,
        format!("/branches/{branch}/kitchen/items/undo"),
        json!({"ids": [pho]}),
    )
    .await;
    assert_eq!(u2.status().as_u16(), 409);
}

#[laravel::test]
async fn san_sang_ca_the_chi_mon_cua_tram(app: Application) {
    let branch = fixture("k03-b").await;
    let s = login(&app, "kitchen", &[branch], Some("kitchen")).await;
    let ga = item(branch, "Gà").await;
    let batch = id(db::query!("SELECT batch_id FROM order_items WHERE id = {ga}")
        .scalar::<i64>()
        .await)
    .await;
    let r = post(
        &app,
        &s,
        format!("/branches/{branch}/kitchen/batches/{batch}/ready"),
        json!({}),
    )
    .await;
    r.assert_ok();
    assert_eq!(r.json()["ids"].as_array().unwrap().len(), 2);
    assert_eq!(status(item(branch, "Bia").await).await, "cooking");
    let r = post(
        &app,
        &s,
        format!("/branches/{branch}/kitchen/batches/{batch}/ready"),
        json!({}),
    )
    .await;
    assert_eq!(r.status().as_u16(), 409);
}

#[laravel::test]
async fn chan_sai_tram_sai_chi_nhanh_phien_dong_va_ids_sai(app: Application) {
    let branch = fixture("k03-c").await;
    let s = login(&app, "kitchen", &[branch], Some("kitchen")).await;
    let bia = item(branch, "Bia").await;
    let r = post(
        &app,
        &s,
        format!("/branches/{branch}/kitchen/items/{bia}/ready"),
        json!({}),
    )
    .await;
    assert_eq!(r.status().as_u16(), 404);
    let bad = post(
        &app,
        &s,
        format!("/branches/{branch}/kitchen/items/undo"),
        json!({"ids": []}),
    )
    .await;
    assert_eq!(bad.status().as_u16(), 422);
    // Manager phải truyền trạm.
    let m = login(&app, "manager", &[branch], None).await;
    let r = post(
        &app,
        &m,
        format!("/branches/{branch}/kitchen/items/{bia}/ready"),
        json!({}),
    )
    .await;
    assert_eq!(r.status().as_u16(), 422);
    let r = post(
        &app,
        &m,
        format!("/branches/{branch}/kitchen/items/{bia}/ready?station=bar"),
        json!({}),
    )
    .await;
    r.assert_ok();
    let pho = item(branch, "Phở").await;
    db::query!("UPDATE table_sessions SET status = 'closed' WHERE branch_id = {branch}")
        .update()
        .await
        .unwrap();
    let r = post(
        &app,
        &s,
        format!("/branches/{branch}/kitchen/items/{pho}/ready"),
        json!({}),
    )
    .await;
    assert_eq!(r.status().as_u16(), 409);
    let st = login(&app, "staff", &[branch], None).await;
    let r = post(
        &app,
        &st,
        format!("/branches/{branch}/kitchen/items/{pho}/ready"),
        json!({}),
    )
    .await;
    assert_eq!(r.status().as_u16(), 403);
}

// ---- K-05: ngưỡng cảnh báo bếp cho màn KDS ----

async fn kitchen_settings(app: &Application, s: &TestResponse, branch: i64) -> TestResponse {
    app.get(format!("/branches/{branch}/kitchen/settings"))
        .with_cookies_from(s)
        .header("Accept", "application/json")
        .await
}

#[laravel::test]
async fn bep_doc_dung_nguong_canh_bao_cua_chi_nhanh(app: Application) {
    let branch = fixture("k05-a").await;
    db::query!("UPDATE branches SET kitchen_alert_minutes = 20 WHERE id = {branch}")
        .update()
        .await
        .unwrap();
    let s = login(&app, "kitchen", &[branch], Some("kitchen")).await;
    kitchen_settings(&app, &s, branch)
        .await
        .assert_ok()
        .assert_json_path("kitchen_alert_minutes", 20);
    let m = login(&app, "manager", &[branch], None).await;
    kitchen_settings(&app, &m, branch)
        .await
        .assert_ok()
        .assert_json_path("kitchen_alert_minutes", 20);
    let o = login(&app, "owner", &[], None).await;
    kitchen_settings(&app, &o, branch)
        .await
        .assert_ok()
        .assert_json_path("kitchen_alert_minutes", 20);
}

#[laravel::test]
async fn nguong_canh_bao_chan_staff_khac_chi_nhanh_va_chua_dang_nhap(app: Application) {
    let branch = fixture("k05-b").await;
    let other = fixture("k05-c").await;
    let st = login(&app, "staff", &[branch], None).await;
    assert_eq!(kitchen_settings(&app, &st, branch).await.status().as_u16(), 403);
    let k = login(&app, "kitchen", &[other], Some("kitchen")).await;
    assert_eq!(kitchen_settings(&app, &k, branch).await.status().as_u16(), 403);
    let r = app
        .get(format!("/branches/{branch}/kitchen/settings"))
        .header("Accept", "application/json")
        .await;
    assert_eq!(r.status().as_u16(), 401);
}

/// RT-11: bấm Sẵn sàng và hoàn tác đều báo màn "Chờ bưng"; thao tác bị từ chối thì không.
#[laravel::test]
async fn san_sang_va_hoan_tac_phat_su_kien_cho_bung(app: Application) {
    let branch = fixture("rt11-a").await;
    let s = login(&app, "kitchen", &[branch], Some("kitchen")).await;
    let pho = item(branch, "Phở").await;
    let broadcasts = broadcast::fake();
    let ready = format!("/branches/{branch}/kitchen/items/{pho}/ready");

    post(&app, &s, ready.clone(), json!({})).await.assert_ok();
    assert_eq!(post(&app, &s, ready, json!({})).await.status().as_u16(), 409);
    broadcasts.assert_broadcasted_times::<ReadyItemsChanged>(1);

    let undo = format!("/branches/{branch}/kitchen/items/undo");
    post(&app, &s, undo, json!({"ids": [pho]})).await.assert_ok();
    broadcasts.assert_broadcasted_times::<ReadyItemsChanged>(2);
    broadcasts.assert_broadcasted_where::<ReadyItemsChanged>(|event| {
        event.channels == [format!("private-branch.{branch}.service")]
    });
}

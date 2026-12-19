//! RT-06: sự kiện trạng thái món phát lên kênh công khai `session.{token}` của phiên bàn.
use app::events::OrderItemStatusChanged;
use app::models::User;
use laravel::broadcast;
use laravel::db;
use laravel::model::create;
use laravel::testing::TestResponse;
use laravel::testing::prelude::*;
use serde_json::json;

struct Fixture {
    branch: i64,
    batch: i64,
    item: i64,
    token: String,
}

async fn one(q: laravel::Result<Option<i64>>) -> i64 {
    q.unwrap().unwrap()
}

/// Chi nhánh + phiên mở + 1 lượt chờ có 1 món `pending` (trạm kitchen); trả fixture.
async fn fixture(code: &str) -> Fixture {
    db::query!("INSERT INTO branches (code, name) VALUES ({code}, {code})")
        .insert()
        .await
        .unwrap();
    let branch = one(db::query!("SELECT id FROM branches WHERE code = {code}")
        .scalar::<i64>()
        .await)
    .await;
    db::query!("INSERT INTO areas (branch_id, name, name_key, created_at, updated_at) VALUES ({branch}, 'A', 'a', NOW(), NOW())")
        .insert()
        .await
        .unwrap();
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
    db::query!(
        "INSERT INTO menu_items (category_id, name, name_key, price, station, created_at, updated_at) \
         VALUES ({cat}, 'Phở', {code}, 1000, 'kitchen', NOW(), NOW())"
    )
    .insert()
    .await
    .unwrap();
    let menu_item = one(db::query!("SELECT id FROM menu_items WHERE name_key = {code}")
        .scalar::<i64>()
        .await)
    .await;
    let key = format!("key-{code}");
    db::query!(
        "INSERT INTO order_batches (session_id, idempotency_key, created_at, updated_at) \
         VALUES ({session}, {key}, NOW(), NOW())"
    )
    .insert()
    .await
    .unwrap();
    let batch = one(db::query!("SELECT id FROM order_batches WHERE idempotency_key = {key}")
        .scalar::<i64>()
        .await)
    .await;
    db::query!(
        "INSERT INTO order_items (batch_id, item_id, item_name_snapshot, unit_price_snapshot, qty, line_total, \
         created_at, updated_at) VALUES ({batch}, {menu_item}, 'Phở', 1000, 2, 2000, NOW(), NOW())"
    )
    .insert()
    .await
    .unwrap();
    let item = one(db::query!("SELECT id FROM order_items WHERE batch_id = {batch}")
        .scalar::<i64>()
        .await)
    .await;
    Fixture {
        branch,
        batch,
        item,
        token,
    }
}

async fn login(app: &Application, role: &str, branch: i64, station: Option<&str>) -> TestResponse {
    let email = format!("{role}@sora.test");
    let user = create!(User {
        name: "Thử",
        email: email.clone(),
        password: "secret-pass",
        role: role
    })
    .await
    .unwrap();
    db::query!("INSERT INTO user_branches (user_id, branch_id, station) VALUES ({user.id}, {branch}, {station})")
        .insert()
        .await
        .unwrap();
    let r = app
        .post("/auth/login")
        .json(json!({"login": email, "password": "secret-pass"}))
        .await;
    r.assert_ok();
    r
}

async fn confirm(app: &Application, s: &TestResponse, f: &Fixture) -> TestResponse {
    app.post(format!("/branches/{}/order-batches/{}/confirm", f.branch, f.batch))
        .with_cookies_from(s)
        .header("Accept", "application/json")
        .await
}

fn assert_item_event(
    b: &broadcast::Broadcasted,
    token: &str,
    item: i64,
    batch: i64,
    status: &str,
    reason: Option<&str>,
) {
    assert_eq!(b.name, "OrderItemStatusChanged");
    assert_eq!(b.channels, [format!("session.{token}")]);
    assert_eq!(b.payload["item_id"], json!(item));
    assert_eq!(b.payload["batch_id"], json!(batch));
    assert_eq!(b.payload["status"], json!(status));
    assert_eq!(b.payload["cancel_reason"], json!(reason));
    assert!(
        b.payload.get("session_token").is_none(),
        "không lộ token phiên trong payload"
    );
}

#[laravel::test]
async fn xac_nhan_phat_su_kien_dang_lam_len_kenh_phien(app: Application) {
    let f = fixture("rt06-a").await;
    let broadcasts = broadcast::fake();
    let staff = login(&app, "staff", f.branch, None).await;

    confirm(&app, &staff, &f).await.assert_ok();

    let events = broadcasts.broadcasted::<OrderItemStatusChanged>();
    assert_eq!(events.len(), 1);
    assert_item_event(&events[0], &f.token, f.item, f.batch, "cooking", None);
}

#[laravel::test]
async fn bep_xong_hoan_tac_va_nhan_vien_phuc_vu_phat_dung_trang_thai(app: Application) {
    let f = fixture("rt06-b").await;
    let broadcasts = broadcast::fake();
    let staff = login(&app, "staff", f.branch, None).await;
    let kitchen = login(&app, "kitchen", f.branch, Some("kitchen")).await;
    confirm(&app, &staff, &f).await.assert_ok();

    let ready = |id: i64| {
        let req = app
            .post(format!("/branches/{}/kitchen/items/{id}/ready", f.branch))
            .with_cookies_from(&kitchen)
            .header("Accept", "application/json");
        async move { req.await }
    };
    ready(f.item).await.assert_ok();
    app.post(format!("/branches/{}/kitchen/items/undo", f.branch))
        .with_cookies_from(&kitchen)
        .header("Accept", "application/json")
        .json(json!({"ids": [f.item]}))
        .await
        .assert_ok();
    ready(f.item).await.assert_ok();
    app.post(format!("/branches/{}/order-items/{}/serve", f.branch, f.item))
        .with_cookies_from(&staff)
        .header("Accept", "application/json")
        .await
        .assert_ok();

    let events = broadcasts.broadcasted::<OrderItemStatusChanged>();
    let statuses: Vec<&str> = events.iter().map(|e| e.payload["status"].as_str().unwrap()).collect();
    assert_eq!(statuses, ["cooking", "ready", "cooking", "ready", "served"]);
    for e in &events {
        assert_eq!(e.channels, [format!("session.{}", f.token)]);
        assert_eq!(e.payload["item_id"], json!(f.item));
        assert_eq!(e.payload["batch_id"], json!(f.batch));
        assert_eq!(e.payload["cancel_reason"], json!(None::<&str>));
    }
}

#[laravel::test]
async fn nhan_vien_huy_mon_phat_trang_thai_da_huy_kem_ly_do(app: Application) {
    let f = fixture("rt06-c").await;
    let broadcasts = broadcast::fake();
    let staff = login(&app, "staff", f.branch, None).await;

    app.post(format!("/branches/{}/order-items/{}/cancel", f.branch, f.item))
        .with_cookies_from(&staff)
        .header("Accept", "application/json")
        .json(json!({"reason": "Hết món"}))
        .await
        .assert_ok();

    let events = broadcasts.broadcasted::<OrderItemStatusChanged>();
    assert_eq!(events.len(), 1);
    assert_item_event(&events[0], &f.token, f.item, f.batch, "cancelled", Some("Hết món"));
}

#[laravel::test]
async fn manager_huy_mon_dang_lam_phat_su_kien(app: Application) {
    let f = fixture("rt06-d").await;
    let broadcasts = broadcast::fake();
    let staff = login(&app, "staff", f.branch, None).await;
    let manager = login(&app, "manager", f.branch, None).await;
    confirm(&app, &staff, &f).await.assert_ok();

    app.post(format!("/branches/{}/order-items/{}/cancel", f.branch, f.item))
        .with_cookies_from(&manager)
        .header("Accept", "application/json")
        .json(json!({"reason": "Làm sai"}))
        .await
        .assert_ok();

    let events = broadcasts.broadcasted::<OrderItemStatusChanged>();
    assert_eq!(events.len(), 2);
    assert_item_event(&events[1], &f.token, f.item, f.batch, "cancelled", Some("Làm sai"));
}

#[laravel::test]
async fn khach_tu_huy_mon_phat_su_kien_khong_can_dang_nhap(app: Application) {
    let f = fixture("rt06-e").await;
    let broadcasts = broadcast::fake();

    app.post(format!("/api/customer/sessions/{}/items/{}/cancel", f.token, f.item))
        .await
        .assert_ok();

    let events = broadcasts.broadcasted::<OrderItemStatusChanged>();
    assert_eq!(events.len(), 1);
    assert_item_event(&events[0], &f.token, f.item, f.batch, "cancelled", Some("Khách tự hủy"));
}

#[laravel::test]
async fn thao_tac_that_bai_khong_phat_su_kien(app: Application) {
    let f = fixture("rt06-f").await;
    let broadcasts = broadcast::fake();
    let staff = login(&app, "staff", f.branch, None).await;

    // Xác nhận lần hai → 409, không phát thêm.
    confirm(&app, &staff, &f).await.assert_ok();
    assert_eq!(confirm(&app, &staff, &f).await.status().as_u16(), 409);
    // Staff không được hủy món đang làm (BR-09) → 403, không phát.
    let r = app
        .post(format!("/branches/{}/order-items/{}/cancel", f.branch, f.item))
        .with_cookies_from(&staff)
        .header("Accept", "application/json")
        .json(json!({"reason": "x"}))
        .await;
    assert_eq!(r.status().as_u16(), 403);
    // Khách tự hủy món đã được xác nhận → 409, không phát.
    let r = app
        .post(format!("/api/customer/sessions/{}/items/{}/cancel", f.token, f.item))
        .await;
    assert_eq!(r.status().as_u16(), 409);

    assert_eq!(broadcasts.broadcasted::<OrderItemStatusChanged>().len(), 1);
}

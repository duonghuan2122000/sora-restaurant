//! S-15: thêm món hộ khách (`POST /branches/{branch}/sessions/{id}/orders`, `source = staff`).
use app::models::User;
use laravel::db;
use laravel::model::create;
use laravel::testing::TestResponse;
use laravel::testing::prelude::*;
use serde_json::{Value, json};

async fn id(r: laravel::Result<Option<i64>>) -> i64 {
    r.unwrap().unwrap()
}

struct Fixture {
    branch: i64,
    session: i64,
    item: i64,
}

/// Dựng chi nhánh + 1 khu + bàn B01 + phiên mở + 1 danh mục + 1 món 30.000đ.
async fn setup(code: &str, auto_confirm: bool, ordering_enabled: i64) -> Fixture {
    db::query!(
        "INSERT INTO branches (code, name, status, auto_confirm, ordering_enabled) \
         VALUES ({code}, {code}, 'active', {auto_confirm}, {ordering_enabled})"
    )
    .insert()
    .await
    .unwrap();
    let branch = id(db::query!("SELECT id FROM branches WHERE code = {code}")
        .scalar::<i64>()
        .await)
    .await;
    db::query!("INSERT INTO areas (branch_id, name, name_key, sort, created_at, updated_at) VALUES ({branch}, 'S', 's', 1, NOW(), NOW())")
        .insert()
        .await
        .unwrap();
    let area = id(db::query!("SELECT id FROM areas WHERE branch_id = {branch}")
        .scalar::<i64>()
        .await)
    .await;
    let qr = format!("qr-{code}-aaaaaaaaaaaaaaaa");
    db::query!(
        "INSERT INTO tables (branch_id, area_id, name, name_key, seats, qr_token, active, created_at, updated_at) \
         VALUES ({branch}, {area}, 'B1', 'b1', 4, {qr}, 1, NOW(), NOW())"
    )
    .insert()
    .await
    .unwrap();
    let table = id(db::query!("SELECT id FROM tables WHERE qr_token = {qr}")
        .scalar::<i64>()
        .await)
    .await;
    let token = format!("sess-{code}-aaaaaaaaaaaaaaaa");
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
    db::query!("INSERT INTO categories (name, name_key, sort, visible, created_at, updated_at) VALUES ('N', 'n', 1, 1, NOW(), NOW())")
        .insert()
        .await
        .unwrap();
    let cat = id(db::query!("SELECT MAX(id) FROM categories").scalar::<i64>().await).await;
    db::query!("INSERT INTO menu_items (category_id, name, name_key, price, station, status, sort, created_at, updated_at) VALUES ({cat}, 'Phở', 'pho', 30000, 'bar', 'on_sale', 1, NOW(), NOW())")
        .insert()
        .await
        .unwrap();
    let item = id(db::query!("SELECT MAX(id) FROM menu_items").scalar::<i64>().await).await;
    Fixture { branch, session, item }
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

fn body(key: &str, lines: Value) -> Value {
    json!({"idempotency_key": key, "lines": lines})
}

async fn post_order(app: &Application, s: &TestResponse, branch: i64, session: i64, body: Value) -> TestResponse {
    app.post(format!("/branches/{branch}/sessions/{session}/orders"))
        .with_cookies_from(s)
        .header("Accept", "application/json")
        .json(body)
        .await
}

#[laravel::test]
async fn them_mon_ho_khach_tao_luot_source_staff(app: Application) {
    let f = setup("s15-a", false, 1).await;
    let s = login(&app, "staff", &[f.branch]).await;
    let r = post_order(
        &app,
        &s,
        f.branch,
        f.session,
        body(
            "staff-key-0001",
            json!([{"item_id": f.item, "qty": 2, "seen_price": 30000, "note": "ít cay"}]),
        ),
    )
    .await;
    assert_eq!(r.status().as_u16(), 201);
    assert_eq!(r.json()["status"], "pending");
    assert_eq!(r.json()["replayed"], false);

    let batch =
        db::query!("SELECT source, session_id, status FROM order_batches WHERE idempotency_key = 'staff-key-0001'")
            .select_one()
            .await
            .unwrap()
            .unwrap();
    assert_eq!(batch.try_get::<String>("source").unwrap(), "staff");
    assert_eq!(batch.try_get::<i64>("session_id").unwrap(), f.session);
    assert_eq!(batch.try_get::<String>("status").unwrap(), "pending");

    let item = db::query!("SELECT item_name_snapshot, unit_price_snapshot, qty, line_total, note FROM order_items")
        .select_one()
        .await
        .unwrap()
        .unwrap();
    assert_eq!(item.try_get::<String>("item_name_snapshot").unwrap(), "Phở");
    assert_eq!(item.try_get::<i64>("unit_price_snapshot").unwrap(), 30000);
    assert_eq!(item.try_get::<i64>("qty").unwrap(), 2);
    assert_eq!(item.try_get::<i64>("line_total").unwrap(), 60000);
    assert_eq!(
        item.try_get::<Option<String>>("note").unwrap().as_deref(),
        Some("ít cay")
    );
}

#[laravel::test]
async fn gui_lai_cung_khoa_khong_tao_trung(app: Application) {
    let f = setup("s15-b", false, 1).await;
    let s = login(&app, "staff", &[f.branch]).await;
    let b = body("staff-key-0002", json!([{"item_id": f.item, "qty": 1}]));
    let r = post_order(&app, &s, f.branch, f.session, b.clone()).await;
    assert_eq!(r.status().as_u16(), 201);
    let r = post_order(&app, &s, f.branch, f.session, b).await;
    assert_eq!(r.status().as_u16(), 200);
    assert_eq!(r.json()["replayed"], true);
    let batches = id(db::query!("SELECT COUNT(*) FROM order_batches").scalar::<i64>().await).await;
    assert_eq!(batches, 1);
}

#[laravel::test]
async fn auto_confirm_va_khong_chan_ordering_disabled(app: Application) {
    let f = setup("s15-c", true, 0).await;
    let s = login(&app, "manager", &[f.branch]).await;
    let r = post_order(
        &app,
        &s,
        f.branch,
        f.session,
        body("staff-key-0003", json!([{"item_id": f.item, "qty": 1}])),
    )
    .await;
    assert_eq!(r.status().as_u16(), 201);
    assert_eq!(r.json()["status"], "confirmed");
}

#[laravel::test]
async fn phien_dong_404_khac_chi_nhanh_403_va_bep_403(app: Application) {
    let f = setup("s15-d", false, 1).await;
    let other = setup("s15-e", false, 1).await;
    let s = login(&app, "staff", &[f.branch]).await;
    let b = body("staff-key-0004", json!([{"item_id": f.item, "qty": 1}]));

    // Phiên khác chi nhánh -> 404 (không lộ dữ liệu chi nhánh khác).
    let r = post_order(&app, &s, f.branch, other.session, b.clone()).await;
    assert_eq!(r.status().as_u16(), 404);

    // Chi nhánh không được giao -> 403 do middleware.
    let r = post_order(&app, &s, other.branch, other.session, b.clone()).await;
    assert_eq!(r.status().as_u16(), 403);

    // Bếp không được thêm món hộ khách.
    let k = login(&app, "kitchen", &[f.branch]).await;
    let r = post_order(&app, &k, f.branch, f.session, b.clone()).await;
    assert_eq!(r.status().as_u16(), 403);

    // Phiên đã đóng -> 409.
    let sid = f.session;
    db::query!("UPDATE table_sessions SET status = 'closed', closed_at = NOW() WHERE id = {sid}")
        .update()
        .await
        .unwrap();
    let r = post_order(&app, &s, f.branch, f.session, b).await;
    assert_eq!(r.status().as_u16(), 409);
    assert_eq!(r.json()["code"], "session_closed");
}

#[laravel::test]
async fn loi_dong_va_gioi_han_dong(app: Application) {
    let f = setup("s15-f", false, 1).await;
    let s = login(&app, "staff", &[f.branch]).await;

    let many: Vec<Value> = (0..51).map(|_| json!({"item_id": f.item, "qty": 1})).collect();
    let r = post_order(&app, &s, f.branch, f.session, body("staff-key-0005", json!(many))).await;
    assert_eq!(r.status().as_u16(), 422);
    assert_eq!(r.json()["code"], "invalid_line_count");

    // Đổi giá -> 422 theo dòng, không tạo lượt.
    let r = post_order(
        &app,
        &s,
        f.branch,
        f.session,
        body(
            "staff-key-0006",
            json!([{"item_id": f.item, "qty": 1}, {"item_id": f.item, "qty": 1, "seen_price": 25000}]),
        ),
    )
    .await;
    assert_eq!(r.status().as_u16(), 422);
    assert_eq!(r.json()["errors"]["line_1"][0], "price_changed:25000:30000");

    // Món tạm hết -> 422 sold_out.
    let item_id = f.item;
    db::query!("UPDATE menu_items SET status = 'sold_out' WHERE id = {item_id}")
        .update()
        .await
        .unwrap();
    let r = post_order(
        &app,
        &s,
        f.branch,
        f.session,
        body("staff-key-0007", json!([{"item_id": f.item, "qty": 1}])),
    )
    .await;
    assert_eq!(r.status().as_u16(), 422);
    assert_eq!(r.json()["errors"]["line_0"][0], "sold_out");

    let batches = id(db::query!("SELECT COUNT(*) FROM order_batches").scalar::<i64>().await).await;
    assert_eq!(batches, 0);
}

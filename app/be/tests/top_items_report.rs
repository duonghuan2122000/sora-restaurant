//! R-04: `GET /branches/{id}/reports/top-items` - top món bán chạy / bán ế.
use app::models::User;
use laravel::db;
use laravel::model::create;
use laravel::testing::TestResponse;
use laravel::testing::prelude::*;
use serde_json::json;

async fn login_as(app: &Application, role: &str) -> (User, TestResponse) {
    let user = create!(User {
        name: "Người thử",
        email: format!("{role}@sora.test"),
        password: "secret-pass",
        role: role
    })
    .await
    .unwrap();
    let r = app
        .post("/auth/login")
        .json(json!({"login": user.email, "password": "secret-pass"}))
        .await;
    r.assert_ok();
    (user, r)
}

async fn get(app: &Application, s: &TestResponse, id: i64, query: &str) -> TestResponse {
    app.get(format!("/branches/{id}/reports/top-items{query}"))
        .with_cookies_from(s)
        .header("Accept", "application/json")
        .await
}

/// Chi nhánh có 1 bàn + 1 món; trả (branch, table, item).
async fn branch(code: &str) -> (i64, i64, i64) {
    db::query!("INSERT INTO branches (code, name, status) VALUES ({code}, {code}, 'active')")
        .insert()
        .await
        .unwrap();
    let b: i64 = db::query!("SELECT id FROM branches WHERE code = {code}")
        .scalar::<i64>()
        .await
        .unwrap()
        .unwrap();
    db::query!("INSERT INTO areas (branch_id, name, name_key, sort, created_at, updated_at) VALUES ({b}, 'Sảnh', 'sanh', 1, NOW(), NOW())")
        .insert().await.unwrap();
    let a: i64 = db::query!("SELECT id FROM areas WHERE branch_id = {b}")
        .scalar::<i64>()
        .await
        .unwrap()
        .unwrap();
    let qr = format!("qr-{code}-aaaaaaaaaaaa");
    db::query!("INSERT INTO tables (branch_id, area_id, name, name_key, seats, qr_token, active, created_at, updated_at) VALUES ({b}, {a}, 'B01', 'b01', 4, {qr}, 1, NOW(), NOW())")
        .insert().await.unwrap();
    let t: i64 = db::query!("SELECT id FROM tables WHERE qr_token = {qr}")
        .scalar::<i64>()
        .await
        .unwrap()
        .unwrap();
    db::query!("INSERT INTO categories (name, name_key, created_at, updated_at) VALUES ({code}, {code}, NOW(), NOW())")
        .insert()
        .await
        .unwrap();
    let c: i64 = db::query!("SELECT id FROM categories WHERE name_key = {code}")
        .scalar::<i64>()
        .await
        .unwrap()
        .unwrap();
    db::query!("INSERT INTO menu_items (category_id, name, name_key, price, created_at, updated_at) VALUES ({c}, {code}, {code}, 1000, NOW(), NOW())")
        .insert().await.unwrap();
    let i: i64 = db::query!("SELECT id FROM menu_items WHERE name_key = {code}")
        .scalar::<i64>()
        .await
        .unwrap()
        .unwrap();
    (b, t, i)
}

/// Phiên đóng lúc `closed_ts` (Unix giây UTC) với các dòng (qty, line_total, status).
async fn session(b: i64, t: i64, item: i64, key: &str, status: &str, closed_ts: i64, lines: &[(i32, i64, &str)]) {
    let token = format!("sess-{key}-aaaaaaaaaaaaaaaa");
    db::query!("INSERT INTO table_sessions (branch_id, table_id, token, status, opened_at, closed_at, created_at, updated_at) VALUES ({b}, {t}, {token}, {status}, FROM_UNIXTIME({closed_ts}), FROM_UNIXTIME({closed_ts}), NOW(), NOW())")
        .insert().await.unwrap();
    let s: i64 = db::query!("SELECT id FROM table_sessions WHERE token = {token}")
        .scalar::<i64>()
        .await
        .unwrap()
        .unwrap();
    db::query!("INSERT INTO order_batches (session_id, idempotency_key, created_at, updated_at) VALUES ({s}, {key}, NOW(), NOW())")
        .insert().await.unwrap();
    let batch: i64 = db::query!("SELECT id FROM order_batches WHERE idempotency_key = {key}")
        .scalar::<i64>()
        .await
        .unwrap()
        .unwrap();
    for &(qty, total, st) in lines {
        db::query!("INSERT INTO order_items (batch_id, item_id, item_name_snapshot, unit_price_snapshot, qty, line_total, status, created_at, updated_at) VALUES ({batch}, {item}, 'x', 1000, {qty}, {total}, {st}, NOW(), NOW())")
            .insert().await.unwrap();
    }
}

/// Unix giây của `hh:00` giờ VN, `days_ago` ngày trước hôm nay (giờ VN).
fn vn_ts(days_ago: i64, hh: i64) -> i64 {
    let today = (laravel::now().timestamp().as_second() + 7 * 3600).div_euclid(86_400);
    (today - days_ago) * 86_400 + hh * 3600 - 7 * 3600
}

#[laravel::test]
async fn top_mon_ban_chay_va_ban_e(app: Application) {
    let (a, ta, ia) = branch("sora-a").await;
    let (b, tb, ib) = branch("sora-b").await;
    // Chi nhánh A: ia bán 3 (served), 1 hủy; phiên mở và chi nhánh B không tính.
    session(
        a,
        ta,
        ia,
        "a1",
        "closed",
        vn_ts(0, 10),
        &[(3, 300, "served"), (1, 50, "cancelled")],
    )
    .await;
    session(a, ta, ia, "a2", "open", vn_ts(0, 10), &[(5, 999, "served")]).await;
    session(b, tb, ib, "b1", "closed", vn_ts(0, 10), &[(9, 9000, "served")]).await;
    let cat: i64 = db::query!("SELECT category_id FROM menu_items WHERE id = {ia}")
        .scalar::<i64>()
        .await
        .unwrap()
        .unwrap();
    db::query!("INSERT INTO menu_items (category_id, name, name_key, price, created_at, updated_at) VALUES ({cat}, 'Ế', 'e', 1000, NOW(), NOW())")
        .insert().await.unwrap();

    let (_, s) = login_as(&app, "owner").await;
    get(&app, &s, a, "")
        .await
        .assert_ok()
        .assert_json_path("items.0.item_id", ia)
        .assert_json_path("items.0.qty", 3)
        .assert_json_path("items.0.revenue", 300);
    get(&app, &s, a, "?sort=worst&limit=1")
        .await
        .assert_ok()
        .assert_json_path("items.0.qty", 0); // món chưa bán được phần nào vẫn hiện
    get(&app, &s, a, &format!("?category_id={cat}&by=revenue"))
        .await
        .assert_ok()
        .assert_json_path("items.0.revenue", 300);
    get(&app, &s, a, &format!("?category_id={}", cat + 1000))
        .await
        .assert_ok()
        .assert_json_path("items", json!([]));
}

#[laravel::test]
async fn phan_quyen_va_validate(app: Application) {
    let (a, _, _) = branch("sora-a").await;
    let (b, _, _) = branch("sora-b").await;
    let (manager, s) = login_as(&app, "manager").await;
    db::query!("INSERT INTO user_branches (user_id, branch_id) VALUES ({manager.id}, {a})")
        .insert()
        .await
        .unwrap();
    get(&app, &s, a, "").await.assert_ok();
    get(&app, &s, b, "").await.assert_forbidden();
    for bad in [
        "?sort=x",
        "?by=x",
        "?limit=0",
        "?limit=99",
        "?hour_from=5&hour_to=5",
        "?from=abc",
    ] {
        get(&app, &s, a, bad).await.assert_unprocessable();
    }
    let (_, staff) = login_as(&app, "staff").await;
    get(&app, &staff, a, "").await.assert_forbidden();
}

//! R-06: `GET /branches/{id}/reports/cancellations` - báo cáo hủy món.
use app::models::User;
use laravel::db;
use laravel::model::create;
use laravel::testing::TestResponse;
use laravel::testing::prelude::*;
use serde_json::json;

async fn login_as(app: &Application, role: &str) -> (User, TestResponse) {
    let user = create!(User {
        name: format!("Người {role}"),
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
    app.get(format!("/branches/{id}/reports/cancellations{query}"))
        .with_cookies_from(s)
        .header("Accept", "application/json")
        .await
}

async fn id_of(table: &str, column: &str, value: &str) -> i64 {
    let query = match (table, column) {
        ("branches", "code") => db::query!("SELECT id FROM branches WHERE code = {value}"),
        ("areas", "branch_id") => db::query!("SELECT id FROM areas WHERE branch_id = {value}"),
        ("tables", "qr_token") => db::query!("SELECT id FROM tables WHERE qr_token = {value}"),
        ("categories", "name_key") => db::query!("SELECT id FROM categories WHERE name_key = {value}"),
        ("menu_items", "name_key") => db::query!("SELECT id FROM menu_items WHERE name_key = {value}"),
        ("table_sessions", "token") => db::query!("SELECT id FROM table_sessions WHERE token = {value}"),
        ("table_sessions", "branch_id") => db::query!("SELECT id FROM table_sessions WHERE branch_id = {value}"),
        ("order_batches", "idempotency_key") => {
            db::query!("SELECT id FROM order_batches WHERE idempotency_key = {value}")
        }
        _ => unreachable!("chưa khai báo {table}.{column}"),
    };
    query.scalar::<i64>().await.unwrap().unwrap()
}

/// Chi nhánh có 1 bàn, 1 món, 1 phiên mở và 1 lượt gọi; trả (branch, batch, item).
async fn branch(code: &str) -> (i64, i64, i64) {
    db::query!("INSERT INTO branches (code, name, status) VALUES ({code}, {code}, 'active')")
        .insert()
        .await
        .unwrap();
    let b = id_of("branches", "code", code).await;
    db::query!("INSERT INTO areas (branch_id, name, name_key, sort, created_at, updated_at) VALUES ({b}, 'Sảnh', 'sanh', 1, NOW(), NOW())")
        .insert().await.unwrap();
    let a = id_of("areas", "branch_id", &b.to_string()).await;
    let qr = format!("qr-{code}-aaaaaaaaaaaa");
    db::query!("INSERT INTO tables (branch_id, area_id, name, name_key, seats, qr_token, active, created_at, updated_at) VALUES ({b}, {a}, 'B01', 'b01', 4, {qr}, 1, NOW(), NOW())")
        .insert().await.unwrap();
    let t = id_of("tables", "qr_token", &qr).await;
    db::query!("INSERT INTO categories (name, name_key, created_at, updated_at) VALUES ({code}, {code}, NOW(), NOW())")
        .insert()
        .await
        .unwrap();
    let c = id_of("categories", "name_key", code).await;
    db::query!("INSERT INTO menu_items (category_id, name, name_key, price, created_at, updated_at) VALUES ({c}, {code}, {code}, 1000, NOW(), NOW())")
        .insert().await.unwrap();
    let i = id_of("menu_items", "name_key", code).await;
    let token = format!("sess-{code}-aaaaaaaaaaaaaaaa");
    db::query!("INSERT INTO table_sessions (branch_id, table_id, token, status, opened_at, created_at, updated_at) VALUES ({b}, {t}, {token}, 'open', NOW(), NOW(), NOW())")
        .insert().await.unwrap();
    let s = id_of("table_sessions", "token", &token).await;
    db::query!("INSERT INTO order_batches (session_id, idempotency_key, created_at, updated_at) VALUES ({s}, {code}, NOW(), NOW())")
        .insert().await.unwrap();
    (b, id_of("order_batches", "idempotency_key", code).await, i)
}

/// Dòng món; `at` = Unix giây UTC lúc hủy (None = món không hủy).
async fn line(batch: i64, item: i64, name: &str, status: &str, by: Option<i64>, at: Option<i64>) {
    db::query!("INSERT INTO order_items (batch_id, item_id, item_name_snapshot, unit_price_snapshot, qty, line_total, status, cancel_reason, cancelled_by, cancelled_at, created_at, updated_at) VALUES ({batch}, {item}, {name}, 1000, 2, 2000, {status}, 'Khách đổi ý', {by}, FROM_UNIXTIME({at}), NOW(), NOW())")
        .insert().await.unwrap();
}

/// Unix giây của `hh:00` giờ VN, `days_ago` ngày trước hôm nay (giờ VN).
fn vn_ts(days_ago: i64, hh: i64) -> i64 {
    let today = (laravel::now().timestamp().as_second() + 7 * 3600).div_euclid(86_400);
    (today - days_ago) * 86_400 + hh * 3600 - 7 * 3600
}

#[laravel::test]
async fn liet_ke_mon_huy_va_tong(app: Application) {
    let (a, ba, ia) = branch("sora-a").await;
    let (_, bb, ib) = branch("sora-b").await;
    let (owner, s) = login_as(&app, "owner").await;
    line(ba, ia, "Cũ", "cancelled", None, Some(vn_ts(1, 0))).await;
    line(ba, ia, "Mới", "cancelled", Some(owner.id), Some(vn_ts(0, 1))).await;
    line(ba, ia, "Ngoài khoảng", "cancelled", None, Some(vn_ts(10, 12))).await;
    line(ba, ia, "Không hủy", "served", None, None).await;
    line(bb, ib, "Chi nhánh khác", "cancelled", None, Some(vn_ts(0, 1))).await;

    get(&app, &s, a, "")
        .await
        .assert_ok()
        .assert_json_path("branch_name", "sora-a")
        .assert_json_path("lines", 2)
        .assert_json_path("qty", 4)
        .assert_json_path("value", 4000)
        .assert_json_path("last_page", 1)
        .assert_json_path("items.0.item_name", "Mới")
        .assert_json_path("items.0.cancelled_by", "Người owner")
        .assert_json_path("items.0.table_name", "B01")
        .assert_json_path("items.0.reason", "Khách đổi ý")
        .assert_json_path("items.0.value", 2000)
        .assert_json_path("items.1.item_name", "Cũ")
        .assert_json_path("items.1.cancelled_by", json!(null));
    get(&app, &s, a, "?page=2")
        .await
        .assert_ok()
        .assert_json_path("lines", 2)
        .assert_json_path("items", json!([]));
}

#[laravel::test]
async fn dong_ban_ghi_nguoi_huy(app: Application) {
    let (a, ba, ia) = branch("sora-a").await;
    let (_, s) = login_as(&app, "owner").await;
    line(ba, ia, "Đang chờ", "pending", None, None).await;
    let session = id_of("table_sessions", "branch_id", &a.to_string()).await;
    app.post(format!("/branches/{a}/sessions/{session}/close?force=true"))
        .with_cookies_from(&s)
        .header("Accept", "application/json")
        .await
        .assert_ok();
    get(&app, &s, a, "")
        .await
        .assert_ok()
        .assert_json_path("items.0.cancelled_by", "Người owner")
        .assert_json_path("items.0.reason", "Đóng bàn");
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
    for bad in ["?from=abc", "?page=0", "?from=2026-02-02&to=2026-02-01"] {
        get(&app, &s, a, bad).await.assert_unprocessable();
    }
    let (_, staff) = login_as(&app, "staff").await;
    get(&app, &staff, a, "").await.assert_forbidden();
}

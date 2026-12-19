//! RT-05: sự kiện đã xác nhận / hủy món → kênh `branch.{id}.kitchen` cho KDS.
use app::events::{OrderBatchConfirmed, OrderItemCancelled};
use app::models::User;
use laravel::broadcast;
use laravel::db;
use laravel::model::create;
use laravel::testing::TestResponse;
use laravel::testing::prelude::*;
use serde_json::json;

async fn one(r: laravel::Result<Option<i64>>) -> i64 {
    r.unwrap().unwrap()
}

struct Fixture {
    branch: i64,
    token: String,
    batch: i64,
    menu_item_id: i64,
    order_item_id: i64,
}

/// Dựng chi nhánh + bàn + phiên mở + danh mục + 1 món menu + 1 lượt gọi `pending` có 1 món `pending`.
async fn setup(code: &str, auto_confirm: bool) -> Fixture {
    db::query!(
        "INSERT INTO branches (code, name, status, auto_confirm) VALUES ({code}, {code}, 'active', {auto_confirm})"
    )
    .insert()
    .await
    .unwrap();
    let branch = one(db::query!("SELECT id FROM branches WHERE code = {code}")
        .scalar::<i64>()
        .await)
    .await;
    db::query!("INSERT INTO areas (branch_id, name, name_key, sort, created_at, updated_at) VALUES ({branch}, 'S', 's', 1, NOW(), NOW())")
        .insert()
        .await
        .unwrap();
    let area = one(db::query!("SELECT id FROM areas WHERE branch_id = {branch}")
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
    let table = one(db::query!("SELECT id FROM tables WHERE qr_token = {qr}")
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
    let session = one(db::query!("SELECT id FROM table_sessions WHERE token = {token}")
        .scalar::<i64>()
        .await)
    .await;
    db::query!("INSERT INTO categories (name, name_key, sort, visible, created_at, updated_at) VALUES ({code}, {code}, 1, 1, NOW(), NOW())")
        .insert()
        .await
        .unwrap();
    let cat = one(db::query!("SELECT id FROM categories WHERE name_key = {code}")
        .scalar::<i64>()
        .await)
    .await;
    let name_key = format!("pho-{code}");
    db::query!(
        "INSERT INTO menu_items (category_id, name, name_key, price, station, status, sort, created_at, updated_at) \
         VALUES ({cat}, 'Phở', {name_key}, 30000, 'kitchen', 'on_sale', 1, NOW(), NOW())"
    )
    .insert()
    .await
    .unwrap();
    let item_id = one(db::query!("SELECT id FROM menu_items WHERE name_key = {name_key}")
        .scalar::<i64>()
        .await)
    .await;
    let key = format!("key-{code}");
    db::query!("INSERT INTO order_batches (session_id, idempotency_key, created_at, updated_at) VALUES ({session}, {key}, NOW(), NOW())")
        .insert()
        .await
        .unwrap();
    let batch = one(db::query!("SELECT id FROM order_batches WHERE idempotency_key = {key}")
        .scalar::<i64>()
        .await)
    .await;
    db::query!(
        "INSERT INTO order_items (batch_id, item_id, item_name_snapshot, unit_price_snapshot, qty, line_total, \
         created_at, updated_at) VALUES ({batch}, {item_id}, 'Phở', 30000, 1, 30000, NOW(), NOW())"
    )
    .insert()
    .await
    .unwrap();
    let order_item_id = one(db::query!("SELECT id FROM order_items WHERE batch_id = {batch}")
        .scalar::<i64>()
        .await)
    .await;
    Fixture {
        branch,
        token,
        batch,
        menu_item_id: item_id,
        order_item_id,
    }
}

async fn login(app: &Application, role: &str, branches: &[i64]) -> TestResponse {
    let email = format!("{role}-{}@sora.test", branches[0]);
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

async fn confirm(app: &Application, s: &TestResponse, branch: i64, batch: i64) -> TestResponse {
    app.post(format!("/branches/{branch}/order-batches/{batch}/confirm"))
        .with_cookies_from(s)
        .header("Accept", "application/json")
        .await
}

#[laravel::test]
async fn xac_nhan_phat_su_kien_len_kenh_bep_chi_nhanh(app: Application) {
    let fx = setup("ke1", false).await;
    let staff = login(&app, "staff", &[fx.branch]).await;
    let broadcasts = broadcast::fake();

    confirm(&app, &staff, fx.branch, fx.batch).await.assert_ok();

    broadcasts.assert_broadcasted_where::<OrderBatchConfirmed>(|event| {
        event.channels == [format!("private-branch.{}.kitchen", fx.branch)]
            && event.payload["branch_id"] == fx.branch
            && event.payload["batch_id"] == fx.batch
    });
}

#[laravel::test]
async fn xac_nhan_that_bai_khong_phat_su_kien(app: Application) {
    let fx = setup("ke2", false).await;
    let kitchen = login(&app, "kitchen", &[fx.branch]).await;
    let staff = login(&app, "staff", &[fx.branch]).await;
    let broadcasts = broadcast::fake();

    // Bếp không có quyền xác nhận → 403, không phát.
    confirm(&app, &kitchen, fx.branch, fx.batch).await.assert_forbidden();
    broadcasts.assert_not_broadcasted::<OrderBatchConfirmed>();

    // Xác nhận lần đầu thành công → phát 1 lần; lần hai 409 → không phát thêm.
    confirm(&app, &staff, fx.branch, fx.batch).await.assert_ok();
    confirm(&app, &staff, fx.branch, fx.batch).await.assert_status(409);
    broadcasts.assert_broadcasted_times::<OrderBatchConfirmed>(1);
}

#[laravel::test]
async fn auto_confirm_phat_su_kien_va_khong_phat_lai_khi_gui_trung(app: Application) {
    let fx = setup("ke3", true).await;
    let broadcasts = broadcast::fake();
    let url = format!("/api/customer/sessions/{}/orders", fx.token);
    let body = json!({"idempotency_key": "auto-key-0001", "lines": [{"item_id": fx.menu_item_id, "qty": 1}]});

    app.post(&url).json(body.clone()).await.assert_status(201);
    broadcasts.assert_broadcasted_where::<OrderBatchConfirmed>(|event| {
        event.channels == [format!("private-branch.{}.kitchen", fx.branch)]
            && event.payload["branch_id"] == fx.branch
            && event.payload["batch_id"].as_i64().is_some()
    });

    // Gửi lại cùng khóa idempotency → replay 200, không phát lại sự kiện.
    app.post(&url).json(body).await.assert_status(200);
    broadcasts.assert_broadcasted_times::<OrderBatchConfirmed>(1);
}

#[laravel::test]
async fn gui_don_cho_xac_nhan_khong_phat_su_kien(app: Application) {
    let fx = setup("ke4", false).await;
    let broadcasts = broadcast::fake();
    app.post(format!("/api/customer/sessions/{}/orders", fx.token))
        .json(json!({"idempotency_key": "pending-key-0001", "lines": [{"item_id": fx.menu_item_id, "qty": 1}]}))
        .await
        .assert_status(201);
    broadcasts.assert_not_broadcasted::<OrderBatchConfirmed>();
}

#[laravel::test]
async fn huy_mon_dang_lam_phat_su_kien(app: Application) {
    let fx = setup("ke5", false).await;
    db::query!("UPDATE order_items SET status = 'cooking', cooking_at = NOW() WHERE batch_id = {fx.batch}")
        .update()
        .await
        .unwrap();
    let manager = login(&app, "manager", &[fx.branch]).await;
    let broadcasts = broadcast::fake();

    app.post(format!(
        "/branches/{}/order-items/{}/cancel",
        fx.branch, fx.order_item_id
    ))
    .with_cookies_from(&manager)
    .header("Accept", "application/json")
    .json(json!({"reason": "Hết nguyên liệu"}))
    .await
    .assert_ok();

    broadcasts.assert_broadcasted_where::<OrderItemCancelled>(|event| {
        event.channels == [format!("private-branch.{}.kitchen", fx.branch)]
            && event.payload["branch_id"] == fx.branch
            && event.payload["batch_id"] == fx.batch
            && event.payload["item_id"] == fx.order_item_id
    });
}

#[laravel::test]
async fn huy_mon_that_bai_khong_phat_su_kien(app: Application) {
    let fx = setup("ke6", false).await;
    db::query!("UPDATE order_items SET status = 'cooking', cooking_at = NOW() WHERE batch_id = {fx.batch}")
        .update()
        .await
        .unwrap();
    let staff = login(&app, "staff", &[fx.branch]).await;
    let manager = login(&app, "manager", &[fx.branch]).await;
    let broadcasts = broadcast::fake();
    let url = format!("/branches/{}/order-items/{}/cancel", fx.branch, fx.order_item_id);

    // Nhân viên không được hủy món Đang làm → 403.
    app.post(&url)
        .with_cookies_from(&staff)
        .header("Accept", "application/json")
        .json(json!({"reason": "Khách đổi ý"}))
        .await
        .assert_forbidden();
    // Quản lý thiếu lý do → 422.
    app.post(&url)
        .with_cookies_from(&manager)
        .header("Accept", "application/json")
        .json(json!({}))
        .await
        .assert_status(422);
    broadcasts.assert_not_broadcasted::<OrderItemCancelled>();
}

#[laravel::test]
async fn khach_tu_huy_mon_cho_xac_nhan_phat_su_kien(app: Application) {
    let fx = setup("ke7", false).await;
    let broadcasts = broadcast::fake();

    app.post(format!(
        "/api/customer/sessions/{}/items/{}/cancel",
        fx.token, fx.order_item_id
    ))
    .await
    .assert_status(200);

    broadcasts.assert_broadcasted_where::<OrderItemCancelled>(|event| {
        event.channels == [format!("private-branch.{}.kitchen", fx.branch)]
            && event.payload["branch_id"] == fx.branch
            && event.payload["batch_id"] == fx.batch
            && event.payload["item_id"] == fx.order_item_id
    });
}

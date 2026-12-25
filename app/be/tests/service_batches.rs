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

// --- S-05: API hủy món ---

async fn first_item(batch: i64) -> i64 {
    db::query!("SELECT id FROM order_items WHERE batch_id = {batch} ORDER BY id LIMIT 1")
        .scalar::<i64>()
        .await
        .unwrap()
        .unwrap()
}

async fn set_item_status(item: i64, status: &str) {
    db::query!("UPDATE order_items SET status = {status} WHERE id = {item}")
        .update()
        .await
        .unwrap();
}

async fn cancel(app: &Application, s: &TestResponse, branch: i64, item: i64, body: serde_json::Value) -> TestResponse {
    app.post(format!("/branches/{branch}/order-items/{item}/cancel"))
        .with_cookies_from(s)
        .header("Accept", "application/json")
        .json(body)
        .await
}

#[laravel::test]
async fn nhan_vien_huy_mon_cho_xac_nhan_khong_can_ly_do_va_ghi_nhat_ky(app: Application) {
    let (branch, batch, _) = fixture("s05-a").await;
    let item = first_item(batch).await;
    let (s, uid) = login(&app, "staff", &[branch]).await;

    let r = cancel(&app, &s, branch, item, json!({})).await;
    r.assert_ok();
    assert_eq!(r.json()["id"], item);
    assert_eq!(r.json()["status"], "cancelled");
    assert_eq!(r.json()["cancelled_by"], uid);
    assert!(r.json()["cancel_reason"].is_null());

    let row = db::query!(
        "SELECT status, cancel_reason, cancelled_by, CAST(cancelled_at AS CHAR) AS cancelled_at \
         FROM order_items WHERE id = {item}"
    )
    .select_one()
    .await
    .unwrap()
    .unwrap();
    assert_eq!(row.try_get::<String>("status").unwrap(), "cancelled");
    assert_eq!(row.try_get::<Option<String>>("cancel_reason").unwrap(), None);
    assert_eq!(row.try_get::<Option<i64>>("cancelled_by").unwrap(), Some(uid));
    assert!(row.try_get::<Option<String>>("cancelled_at").unwrap().is_some());

    let log = db::query!(
        "SELECT user_id, branch_id, entity, entity_id, `before`, `after` FROM audit_logs WHERE action = 'order_item.cancel'"
    )
    .select_one()
    .await
    .unwrap()
    .unwrap();
    assert_eq!(log.try_get::<i64>("user_id").unwrap(), uid);
    assert_eq!(log.try_get::<i64>("branch_id").unwrap(), branch);
    assert_eq!(log.try_get::<String>("entity").unwrap(), "order_item");
    assert_eq!(log.try_get::<String>("entity_id").unwrap(), item.to_string());
    assert_eq!(log.try_get::<serde_json::Value>("before").unwrap()["status"], "pending");
    assert_eq!(
        log.try_get::<serde_json::Value>("after").unwrap()["status"],
        "cancelled"
    );

    // Hủy lần hai → 409, không ghi thêm nhật ký.
    let r = cancel(&app, &s, branch, item, json!({})).await;
    assert_eq!(r.status().as_u16(), 409);
    assert_eq!(r.json()["code"], "item_not_cancellable");
    let n = db::query!("SELECT COUNT(*) AS n FROM audit_logs WHERE action = 'order_item.cancel'")
        .scalar::<i64>()
        .await
        .unwrap()
        .unwrap();
    assert_eq!(n, 1);
}

#[laravel::test]
async fn quan_ly_va_chu_huy_mon_dang_lam_bat_buoc_ly_do(app: Application) {
    let (branch, batch, _) = fixture("s05-b").await;
    let item = first_item(batch).await;
    set_item_status(item, "cooking").await;
    let (m, mid) = login(&app, "manager", &[branch]).await;

    // Thiếu lý do / toàn khoảng trắng / quá dài → 422 trường reason, món giữ nguyên.
    for body in [json!({}), json!({"reason": "   "}), json!({"reason": "x".repeat(501)})] {
        let r = cancel(&app, &m, branch, item, body).await;
        assert_eq!(r.status().as_u16(), 422);
        assert!(r.json()["errors"]["reason"].is_array());
    }
    let st = db::query!("SELECT status FROM order_items WHERE id = {item}")
        .scalar::<String>()
        .await
        .unwrap();
    assert_eq!(st.as_deref(), Some("cooking"));

    // Manager hủy kèm lý do → 200, lưu lý do đã trim, có nhật ký.
    let r = cancel(&app, &m, branch, item, json!({"reason": "  hết nguyên liệu  "})).await;
    r.assert_ok();
    assert_eq!(r.json()["cancel_reason"], "hết nguyên liệu");
    let row = db::query!("SELECT status, cancel_reason, cancelled_by FROM order_items WHERE id = {item}")
        .select_one()
        .await
        .unwrap()
        .unwrap();
    assert_eq!(row.try_get::<String>("status").unwrap(), "cancelled");
    assert_eq!(
        row.try_get::<Option<String>>("cancel_reason").unwrap().as_deref(),
        Some("hết nguyên liệu")
    );
    assert_eq!(row.try_get::<Option<i64>>("cancelled_by").unwrap(), Some(mid));
    let after = db::query!("SELECT `after` FROM audit_logs WHERE action = 'order_item.cancel'")
        .select_one()
        .await
        .unwrap()
        .unwrap();
    let after: serde_json::Value = after.try_get("after").unwrap();
    assert_eq!(after["status"], "cancelled");
    assert_eq!(after["cancel_reason"], "hết nguyên liệu");
}

#[laravel::test]
async fn chu_huy_duoc_mon_dang_lam_va_nhan_vien_thi_khong(app: Application) {
    let (branch, batch, _) = fixture("s05-c").await;
    let item1 = first_item(batch).await;
    set_item_status(item1, "cooking").await;
    db::query!(
        "INSERT INTO order_items (batch_id, item_id, item_name_snapshot, unit_price_snapshot, qty, line_total, status, \
         created_at, updated_at) SELECT batch_id, item_id, 'Bún', 1000, 1, 1000, 'cooking', NOW(), NOW() \
         FROM order_items WHERE id = {item1}"
    )
    .insert()
    .await
    .unwrap();
    let item2 = db::query!("SELECT id FROM order_items WHERE batch_id = {batch} AND item_name_snapshot = 'Bún'")
        .scalar::<i64>()
        .await
        .unwrap()
        .unwrap();

    // Staff không được hủy món Đang làm kể cả có lý do.
    let (s, _) = login(&app, "staff", &[branch]).await;
    let r = cancel(&app, &s, branch, item1, json!({"reason": "khách đổi ý"})).await;
    assert_eq!(r.status().as_u16(), 403);
    assert_eq!(r.json()["code"], "forbidden");
    let st = db::query!("SELECT status FROM order_items WHERE id = {item1}")
        .scalar::<String>()
        .await
        .unwrap();
    assert_eq!(st.as_deref(), Some("cooking"));
    assert_eq!(
        db::query!("SELECT COUNT(*) AS n FROM audit_logs WHERE action = 'order_item.cancel'")
            .scalar::<i64>()
            .await
            .unwrap()
            .unwrap(),
        0
    );

    // Owner hủy được món Đang làm kèm lý do.
    let (o, oid) = login(&app, "owner", &[]).await;
    let r = cancel(&app, &o, branch, item2, json!({"reason": "làm sai"})).await;
    r.assert_ok();
    assert_eq!(r.json()["cancelled_by"], oid);
}

#[laravel::test]
async fn khong_huy_duoc_mon_da_xong_phien_dong_chi_nhanh_khac_va_khoi_bep(app: Application) {
    let (branch, batch, _) = fixture("s05-d").await;
    let item = first_item(batch).await;
    let other = fixture("s05-e").await.0;
    let other_item = first_item(fixture("s05-f").await.1).await;
    let (m, _) = login(&app, "manager", &[branch]).await;

    // Món Sẵn sàng / Đã phục vụ → 409 `item_not_cancellable`.
    for st in ["ready", "served"] {
        set_item_status(item, st).await;
        let r = cancel(&app, &m, branch, item, json!({"reason": "x"})).await;
        assert_eq!(r.status().as_u16(), 409);
        assert_eq!(r.json()["code"], "item_not_cancellable");
    }
    set_item_status(item, "pending").await;

    // Món chi nhánh khác → 404.
    let r = cancel(&app, &m, branch, other_item, json!({})).await;
    assert_eq!(r.status().as_u16(), 404);
    // Không được giao chi nhánh kia → 403.
    let r = cancel(&app, &m, other, other_item, json!({})).await;
    assert_eq!(r.status().as_u16(), 403);

    // Phiên đã đóng → 409 `session_closed`.
    let session: i64 = db::query!("SELECT session_id FROM order_batches WHERE id = {batch}")
        .scalar::<i64>()
        .await
        .unwrap()
        .unwrap();
    db::query!("UPDATE table_sessions SET status = 'closed' WHERE id = {session}")
        .update()
        .await
        .unwrap();
    let r = cancel(&app, &m, branch, item, json!({})).await;
    assert_eq!(r.status().as_u16(), 409);
    assert_eq!(r.json()["code"], "session_closed");

    // Bếp không được gọi API hủy món.
    let (k, _) = login(&app, "kitchen", &[branch]).await;
    let r = cancel(&app, &k, branch, item, json!({})).await;
    assert_eq!(r.status().as_u16(), 403);
}

#[laravel::test]
async fn ly_do_qua_dai_bi_tu_choi_ke_ca_mon_cho_xac_nhan(app: Application) {
    let (branch, batch, _) = fixture("s05-g").await;
    let item = first_item(batch).await;
    let (s, _) = login(&app, "staff", &[branch]).await;
    let r = cancel(&app, &s, branch, item, json!({"reason": "x".repeat(501)})).await;
    assert_eq!(r.status().as_u16(), 422);
    assert!(r.json()["errors"]["reason"].is_array());
    let r = cancel(&app, &s, branch, item, json!({"reason": 123})).await;
    assert_eq!(r.status().as_u16(), 422);
}

// --- S-10: API "Chờ bưng" + đánh dấu Đã phục vụ ---

async fn add_item(batch: i64, item_id: i64, name: &str, status: &str, ready_at: Option<&str>) -> i64 {
    db::query!(
        "INSERT INTO order_items (batch_id, item_id, item_name_snapshot, unit_price_snapshot, qty, note, line_total, \
         status, ready_at, created_at, updated_at) VALUES ({batch}, {item_id}, {name}, 1000, 1, 'ít hành', 1000, \
         {status}, {ready_at}, NOW(), NOW())"
    )
    .insert()
    .await
    .unwrap();
    one(db::query!("SELECT MAX(id) FROM order_items WHERE batch_id = {batch}")
        .scalar::<i64>()
        .await)
    .await
}

async fn ready_list(app: &Application, s: &TestResponse, branch: i64) -> TestResponse {
    app.get(format!("/branches/{branch}/order-items/ready"))
        .with_cookies_from(s)
        .header("Accept", "application/json")
        .await
}

async fn serve(app: &Application, s: &TestResponse, branch: i64, item: i64) -> TestResponse {
    app.post(format!("/branches/{branch}/order-items/{item}/serve"))
        .with_cookies_from(s)
        .header("Accept", "application/json")
        .await
}

#[laravel::test]
async fn cho_bung_chi_gom_mon_ready_cua_phien_mo_dung_chi_nhanh_sap_cu_truoc(app: Application) {
    let (branch, batch, session) = fixture("s10-a").await;
    let (other_branch, other_batch, _) = fixture("s10-b").await;
    let first = first_item(batch).await;
    db::query!("UPDATE order_items SET status = 'ready', ready_at = '2026-01-01 10:05:00' WHERE id = {first}")
        .update()
        .await
        .unwrap();
    let menu_item = db::query!("SELECT item_id FROM order_items WHERE id = {first}")
        .scalar::<i64>()
        .await
        .unwrap()
        .unwrap();
    // Món Đang làm không lên Chờ bưng; món ready xong sớm hơn phải đứng trước.
    let _cooking = add_item(batch, menu_item, "Đang làm", "cooking", None).await;
    let second = add_item(batch, menu_item, "Bún", "ready", Some("2026-01-01 10:00:00")).await;
    let other_item = first_item(other_batch).await;
    db::query!("UPDATE order_items SET status = 'ready', ready_at = NOW() WHERE id = {other_item}")
        .update()
        .await
        .unwrap();

    let (s, _) = login(&app, "staff", &[branch]).await;
    let r = ready_list(&app, &s, branch).await;
    r.assert_ok();
    let j = r.json();
    let arr = j.as_array().unwrap();
    assert_eq!(arr.len(), 2);
    assert_eq!(arr[0]["id"], second);
    assert_eq!(arr[0]["name"], "Bún");
    assert_eq!(arr[0]["table_name"], "B01");
    assert_eq!(arr[0]["qty"], 1);
    assert_eq!(arr[0]["note"], "ít hành");
    assert_eq!(arr[0]["session_id"], session);
    assert!(
        arr[0]["ready_at"]
            .as_str()
            .is_some_and(|t| t.starts_with("2026-01-01 10:00:00"))
    );
    assert_eq!(arr[1]["id"], first);

    // Phiên đóng → món ready không còn trên Chờ bưng.
    db::query!("UPDATE table_sessions SET status = 'closed' WHERE id = {session}")
        .update()
        .await
        .unwrap();
    let r = ready_list(&app, &s, branch).await;
    r.assert_ok();
    assert!(r.json().as_array().unwrap().is_empty());
    let _ = other_branch;
}

#[laravel::test]
async fn danh_dau_da_phuc_vu_thanh_cong_va_bien_khoi_cho_bung(app: Application) {
    let (branch, batch, _) = fixture("s10-c").await;
    let item = first_item(batch).await;
    db::query!("UPDATE order_items SET status = 'ready', ready_at = NOW() WHERE id = {item}")
        .update()
        .await
        .unwrap();
    let (s, _) = login(&app, "staff", &[branch]).await;
    assert_eq!(ready_list(&app, &s, branch).await.json().as_array().unwrap().len(), 1);

    let r = serve(&app, &s, branch, item).await;
    r.assert_ok();
    let j = r.json();
    assert_eq!(j["id"], item);
    assert_eq!(j["status"], "served");
    assert!(j["served_at"].as_str().is_some_and(|t| !t.is_empty()));
    let row = db::query!("SELECT status, CAST(served_at AS CHAR) AS served_at FROM order_items WHERE id = {item}")
        .select_one()
        .await
        .unwrap()
        .unwrap();
    assert_eq!(row.try_get::<String>("status").unwrap(), "served");
    assert!(row.try_get::<Option<String>>("served_at").unwrap().is_some());
    assert!(ready_list(&app, &s, branch).await.json().as_array().unwrap().is_empty());

    // Phục vụ lần hai → 409 item_not_ready.
    let r = serve(&app, &s, branch, item).await;
    assert_eq!(r.status().as_u16(), 409);
    assert_eq!(r.json()["code"], "item_not_ready");
}

#[laravel::test]
async fn chi_danh_dau_duoc_mon_dang_ready(app: Application) {
    let (branch, batch, _) = fixture("s10-d").await;
    let item = first_item(batch).await;
    let (s, _) = login(&app, "manager", &[branch]).await;
    for status in ["pending", "cooking", "served", "cancelled"] {
        db::query!("UPDATE order_items SET status = {status} WHERE id = {item}")
            .update()
            .await
            .unwrap();
        let r = serve(&app, &s, branch, item).await;
        assert_eq!(r.status().as_u16(), 409, "trạng thái {status}");
        assert_eq!(r.json()["code"], "item_not_ready");
        let cur = db::query!("SELECT status FROM order_items WHERE id = {item}")
            .scalar::<String>()
            .await
            .unwrap();
        assert_eq!(cur.as_deref(), Some(status));
    }
}

#[laravel::test]
async fn serve_chan_sai_quyen_sai_chi_nhanh_va_phien_dong(app: Application) {
    let (branch, batch, session) = fixture("s10-e").await;
    let (other_branch, other_batch, _) = fixture("s10-f").await;
    let item = first_item(batch).await;
    let other_item = first_item(other_batch).await;
    for id in [item, other_item] {
        db::query!("UPDATE order_items SET status = 'ready', ready_at = NOW() WHERE id = {id}")
            .update()
            .await
            .unwrap();
    }

    // Nhân viên chi nhánh khác và bếp bị chặn 403 ở cả hai API.
    let (s_other, _) = login(&app, "staff", &[other_branch]).await;
    let r = serve(&app, &s_other, branch, item).await;
    assert_eq!(r.status().as_u16(), 403);
    assert_eq!(ready_list(&app, &s_other, branch).await.status().as_u16(), 403);
    let (k, _) = login(&app, "kitchen", &[branch]).await;
    assert_eq!(serve(&app, &k, branch, item).await.status().as_u16(), 403);
    assert_eq!(ready_list(&app, &k, branch).await.status().as_u16(), 403);

    // Owner thao tác trên mọi chi nhánh: món không thuộc chi nhánh → 404.
    let (owner, _) = login(&app, "owner", &[]).await;
    let r = serve(&app, &owner, branch, other_item).await;
    assert_eq!(r.status().as_u16(), 404);
    assert_eq!(
        db::query!("SELECT status FROM order_items WHERE id = {other_item}")
            .scalar::<String>()
            .await
            .unwrap()
            .as_deref(),
        Some("ready")
    );

    // Phiên đã đóng → 409 session_closed.
    db::query!("UPDATE table_sessions SET status = 'closed' WHERE id = {session}")
        .update()
        .await
        .unwrap();
    let r = serve(&app, &owner, branch, item).await;
    assert_eq!(r.status().as_u16(), 409);
    assert_eq!(r.json()["code"], "session_closed");
    assert_eq!(
        db::query!("SELECT status FROM order_items WHERE id = {item}")
            .scalar::<String>()
            .await
            .unwrap()
            .as_deref(),
        Some("ready")
    );
}

/// T-04: hai nhân viên cùng hủy một món Chờ xác nhận gần như đồng thời →
/// chỉ một request thắng (200), request còn lại nhận lỗi rõ ràng, không có
/// trạng thái mâu thuẫn (đúng 1 dòng `cancelled`, đúng 1 nhật ký hủy).
#[laravel::test]
async fn hai_nhan_vien_huy_dong_thoi_cung_mon_chi_mot_thanh_cong(app: Application) {
    let (branch, batch, _) = fixture("t04-a").await;
    let item = first_item(batch).await;
    let (s1, _) = login(&app, "staff", &[branch]).await;
    let (s2, _) = login(&app, "manager", &[branch]).await;

    let (r1, r2) = tokio::join!(
        cancel(&app, &s1, branch, item, json!({})),
        cancel(&app, &s2, branch, item, json!({})),
    );

    let codes = [r1.status().as_u16(), r2.status().as_u16()];
    let ok_count = codes.iter().filter(|c| **c == 200).count();
    assert_eq!(ok_count, 1, "phải có đúng 1 request thắng, codes = {codes:?}");
    let loser = if r1.status().as_u16() == 200 { &r2 } else { &r1 };
    assert_eq!(loser.status().as_u16(), 409);
    assert_eq!(loser.json()["code"], "item_not_cancellable");

    let row = db::query!("SELECT status, cancelled_by FROM order_items WHERE id = {item}")
        .select_one()
        .await
        .unwrap()
        .unwrap();
    assert_eq!(row.try_get::<String>("status").unwrap(), "cancelled");
    assert!(row.try_get::<Option<i64>>("cancelled_by").unwrap().is_some());

    let n =
        db::query!("SELECT COUNT(*) AS n FROM audit_logs WHERE action = 'order_item.cancel' AND entity_id = {item}")
            .scalar::<i64>()
            .await
            .unwrap()
            .unwrap_or(0);
    assert_eq!(n, 1, "chỉ được ghi đúng 1 nhật ký hủy cho món này");
}

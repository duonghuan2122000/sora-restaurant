//! P-02: món riêng chi nhánh — tạo/sửa Nháp, gửi duyệt; không lộ cho khách và chi nhánh khác.
use app::models::User;
use app::services::effective_menu::for_branch;
use laravel::db;
use laravel::model::create;
use laravel::testing::TestResponse;
use laravel::testing::prelude::*;
use serde_json::{Value, json};

async fn branch(code: &str) -> i64 {
    db::query!("INSERT INTO branches (code, name) VALUES ({code}, {code})")
        .insert()
        .await
        .unwrap();
    db::query!("SELECT id FROM branches WHERE code = {code}")
        .scalar::<i64>()
        .await
        .unwrap()
        .unwrap()
}

async fn category() -> i64 {
    db::query!("INSERT INTO categories (name, name_key, sort) VALUES ('Đặc sản', 'đặc sản', 1)")
        .insert()
        .await
        .unwrap();
    db::query!("SELECT MAX(id) FROM categories")
        .scalar::<i64>()
        .await
        .unwrap()
        .unwrap()
}

async fn login(app: &Application, role: &str, branches: &[i64]) -> TestResponse {
    let email = format!("{role}-p02@sora.test");
    let user = create!(User {
        name: "Người thử",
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
    let response = app
        .post("/auth/login")
        .json(json!({"login": email, "password": "secret-pass"}))
        .await;
    response.assert_ok();
    response
}

async fn post(app: &Application, who: &TestResponse, url: String, body: Value) -> TestResponse {
    app.post(url)
        .with_cookies_from(who)
        .header("Accept", "application/json")
        .json(body)
        .await
}

async fn put(app: &Application, who: &TestResponse, url: String, body: Value) -> TestResponse {
    app.put(url)
        .with_cookies_from(who)
        .header("Accept", "application/json")
        .json(body)
        .await
}

async fn get(app: &Application, who: &TestResponse, url: String) -> TestResponse {
    app.get(url)
        .with_cookies_from(who)
        .header("Accept", "application/json")
        .await
}

fn item(cat: i64, name: &str) -> Value {
    json!({"category_id": cat, "name": name, "price": 55000, "station": "kitchen"})
}

async fn visible(branch: i64, id: i64) -> bool {
    for_branch(branch).await.unwrap().iter().any(|i| i.id == id)
}

#[laravel::test]
async fn tao_sua_gui_duyet_khong_lo_ra_menu(app: Application) -> laravel::Result<()> {
    let (a, b) = (branch("p02-a").await, branch("p02-b").await);
    let cat = category().await;
    let manager = login(&app, "manager", &[a]).await;

    // Gửi kèm approval_status cũng vẫn là Nháp.
    let mut body = item(cat, "Bún cá");
    body["approval_status"] = json!("approved");
    let res = post(&app, &manager, format!("/branches/{a}/own-items"), body).await;
    res.assert_status(201);
    assert_eq!(res.json()["approval_status"], "draft");
    let id = res.json()["id"].as_i64().unwrap();
    assert!(!visible(a, id).await && !visible(b, id).await);

    let url = format!("/branches/{a}/own-items/{id}");
    let res = put(&app, &manager, url.clone(), json!({"price": 60000})).await;
    res.assert_ok();
    assert_eq!(res.json()["price"], 60000);

    let res = post(&app, &manager, format!("{url}/submit"), json!({})).await;
    res.assert_ok();
    assert_eq!(res.json()["approval_status"], "pending");
    assert!(!visible(a, id).await && !visible(b, id).await);
    let proposed = db::query!("SELECT proposed FROM item_approvals WHERE item_id = {id}")
        .scalar::<String>()
        .await?
        .expect("có lần gửi duyệt");
    assert_eq!(serde_json::from_str::<Value>(&proposed).unwrap()["price"], 60000);

    // Đang chờ duyệt: khóa sửa và gửi lại.
    put(&app, &manager, url.clone(), json!({"price": 1000}))
        .await
        .assert_status(409);
    post(&app, &manager, format!("{url}/submit"), json!({}))
        .await
        .assert_status(409);

    // Bị từ chối (P-04 sẽ làm API; ở đây ghi thẳng CSDL): thấy lý do, sửa và gửi lại được.
    db::query!("UPDATE menu_items SET approval_status = 'rejected' WHERE id = {id}")
        .update()
        .await?;
    db::query!("UPDATE item_approvals SET decision = 'rejected', reject_reason = 'Giá cao' WHERE item_id = {id}")
        .update()
        .await?;
    let res = get(&app, &manager, format!("/branches/{a}/own-items")).await;
    res.assert_ok();
    assert_eq!(res.json()[0]["reject_reason"], "Giá cao");
    put(&app, &manager, url.clone(), json!({"price": 50000}))
        .await
        .assert_ok();
    let res = post(&app, &manager, format!("{url}/submit"), json!({})).await;
    res.assert_ok();
    assert_eq!(res.json()["reject_reason"], Value::Null);

    // Đã duyệt: sửa không ghi đè bản khách đang thấy, chỉ lưu đề xuất chờ duyệt lại (P-07).
    db::query!("UPDATE menu_items SET approval_status = 'approved' WHERE id = {id}")
        .update()
        .await?;
    db::query!("UPDATE item_approvals SET decision = 'approved' WHERE item_id = {id} ORDER BY id DESC LIMIT 1")
        .update()
        .await?;
    assert!(visible(a, id).await && !visible(b, id).await);
    let res = put(
        &app,
        &manager,
        url.clone(),
        json!({"price": 1000, "name": "Bún cá đặc biệt"}),
    )
    .await;
    res.assert_ok();
    assert_eq!(res.json()["price"], 50000, "khách vẫn thấy giá cũ");
    assert_eq!(res.json()["name"], "Bún cá", "khách vẫn thấy tên cũ");
    assert_eq!(res.json()["edit_pending"], true);
    let menu = for_branch(a).await?;
    let shown = menu.iter().find(|i| i.id == id).expect("món vẫn hiện");
    assert_eq!(shown.price, 50000);

    // Đang có đề xuất chờ duyệt: không gửi thêm được.
    put(&app, &manager, url.clone(), json!({"price": 2000}))
        .await
        .assert_status(409);

    // Báo hết món không cần duyệt, kể cả khi đang có đề xuất sửa chờ duyệt.
    let res = app
        .patch(format!("{url}/status"))
        .with_cookies_from(&manager)
        .header("Accept", "application/json")
        .json(json!({"status": "sold_out"}))
        .await;
    res.assert_ok();
    assert_eq!(res.json()["status"], "sold_out");
    assert_eq!(res.json()["edit_pending"], true, "báo hết không đụng đề xuất sửa");

    let audits = db::query!("SELECT COUNT(*) FROM audit_logs WHERE branch_id = {a} AND action LIKE 'own_item.%'")
        .scalar::<i64>()
        .await?
        .unwrap_or(0);
    assert_eq!(audits, 7);
    Ok(())
}

#[laravel::test]
async fn phan_quyen_theo_chi_nhanh_va_khong_lo_qua_api_menu_chung(app: Application) -> laravel::Result<()> {
    let (a, b) = (branch("p02-c").await, branch("p02-d").await);
    let cat = category().await;
    let manager = login(&app, "manager", &[a]).await;
    let owner = login(&app, "owner", &[]).await;
    let staff = login(&app, "staff", &[a]).await;

    let res = post(&app, &manager, format!("/branches/{a}/own-items"), item(cat, "Bún cá")).await;
    res.assert_status(201);
    let id = res.json()["id"].as_i64().unwrap();

    post(&app, &manager, format!("/branches/{b}/own-items"), item(cat, "Món lạ"))
        .await
        .assert_status(403);
    post(&app, &staff, format!("/branches/{a}/own-items"), item(cat, "Món lạ"))
        .await
        .assert_status(403);
    // Owner vào đúng đường của chi nhánh B cũng không đụng được món của A.
    put(
        &app,
        &owner,
        format!("/branches/{b}/own-items/{id}"),
        json!({"price": 1000}),
    )
    .await
    .assert_status(404);
    post(&app, &owner, format!("/branches/{b}/own-items/{id}/submit"), json!({}))
        .await
        .assert_status(404);
    let res = get(&app, &owner, format!("/branches/{b}/own-items")).await;
    res.assert_ok();
    assert_eq!(res.json(), json!([]));
    get(&app, &owner, format!("/menu/items/{id}")).await.assert_status(404);
    assert_eq!(get(&app, &owner, "/menu/items".into()).await.json(), json!([]));

    // Trùng tên trong cùng chi nhánh bị chặn; món riêng không chặn tên menu chung.
    post(&app, &manager, format!("/branches/{a}/own-items"), item(cat, "bún cá"))
        .await
        .assert_status(422);
    post(&app, &owner, "/menu/items".into(), item(cat, "Bún cá"))
        .await
        .assert_status(201);
    // Gửi duyệt phải kiểm lại: giờ đã trùng món chung.
    post(
        &app,
        &manager,
        format!("/branches/{a}/own-items/{id}/submit"),
        json!({}),
    )
    .await
    .assert_status(422);
    Ok(())
}

#[laravel::test]
async fn owner_duyet_hoac_tu_choi_co_ly_do(app: Application) -> laravel::Result<()> {
    let (a, b) = (branch("p04-a").await, branch("p04-b").await);
    let cat = category().await;
    let manager = login(&app, "manager", &[a]).await;
    let owner = login(&app, "owner", &[]).await;

    let res = post(&app, &manager, format!("/branches/{a}/own-items"), item(cat, "Bún cá")).await;
    res.assert_status(201);
    let id = res.json()["id"].as_i64().unwrap();
    let url = format!("/branches/{a}/own-items/{id}");

    // Còn Nháp thì chưa duyệt được.
    post(&app, &owner, format!("{url}/approve"), json!({}))
        .await
        .assert_status(409);
    post(&app, &manager, format!("{url}/submit"), json!({}))
        .await
        .assert_ok();

    // Manager không được tự duyệt; chi nhánh khác không thấy món; lý do bắt buộc.
    post(&app, &manager, format!("{url}/approve"), json!({}))
        .await
        .assert_status(403);
    post(&app, &manager, format!("{url}/reject"), json!({"reason": "x"}))
        .await
        .assert_status(403);
    post(&app, &owner, format!("/branches/{b}/own-items/{id}/approve"), json!({}))
        .await
        .assert_status(404);
    for body in [json!({}), json!({"reason": "   "}), json!({"reason": "a".repeat(501)})] {
        post(&app, &owner, format!("{url}/reject"), body)
            .await
            .assert_status(422);
    }

    let res = post(&app, &owner, format!("{url}/reject"), json!({"reason": " Giá cao "})).await;
    res.assert_ok();
    assert_eq!(res.json()["approval_status"], "rejected");
    assert_eq!(res.json()["reject_reason"], "Giá cao");
    assert!(!visible(a, id).await);
    post(&app, &owner, format!("{url}/approve"), json!({}))
        .await
        .assert_status(409);

    // Gửi lại rồi duyệt: chỉ lần gửi mới nhất đổi, lần cũ giữ kết quả từ chối.
    post(&app, &manager, format!("{url}/submit"), json!({}))
        .await
        .assert_ok();
    let res = post(&app, &owner, format!("{url}/approve"), json!({})).await;
    res.assert_ok();
    assert_eq!(res.json()["approval_status"], "approved");
    assert!(visible(a, id).await && !visible(b, id).await);
    for decision in ["rejected", "approved"] {
        let count = db::query!(
            "SELECT COUNT(*) FROM item_approvals WHERE item_id = {id} AND decision = {decision} \
             AND decided_by IS NOT NULL AND decided_at IS NOT NULL"
        )
        .scalar::<i64>()
        .await?;
        assert_eq!(count, Some(1));
    }
    let audits = db::query!(
        "SELECT COUNT(*) FROM audit_logs WHERE branch_id = {a} AND action IN ('own_item.approve', 'own_item.reject')"
    )
    .scalar::<i64>()
    .await?;
    assert_eq!(audits, Some(2));

    // P-07: sửa món đã duyệt chỉ là đề xuất — từ chối thì bản khách thấy giữ nguyên, không bị khóa Từ chối.
    let res = put(&app, &manager, url.clone(), json!({"price": 70000})).await;
    res.assert_ok();
    assert_eq!(res.json()["edit_pending"], true);
    let res = post(
        &app,
        &owner,
        format!("{url}/reject"),
        json!({"reason": "Giá đề xuất quá cao"}),
    )
    .await;
    res.assert_ok();
    assert_eq!(res.json()["approval_status"], "approved");
    assert_eq!(res.json()["price"], 55000, "giá cũ vẫn giữ nguyên");
    assert_eq!(res.json()["edit_pending"], false);
    assert_eq!(res.json()["reject_reason"], "Giá đề xuất quá cao");
    assert!(visible(a, id).await);

    // Gửi đề xuất khác rồi được duyệt: áp dụng vào bản hiển thị, vẫn ở trạng thái Đã duyệt.
    let res = put(&app, &manager, url.clone(), json!({"price": 65000})).await;
    res.assert_ok();
    let res = post(&app, &owner, format!("{url}/approve"), json!({})).await;
    res.assert_ok();
    assert_eq!(res.json()["approval_status"], "approved");
    assert_eq!(res.json()["price"], 65000);
    assert_eq!(res.json()["edit_pending"], false);
    assert_eq!(res.json()["reject_reason"], Value::Null);
    Ok(())
}

/// Tên mọi món trong phản hồi menu khách.
async fn menu_names(app: &Application, url: &str) -> Vec<String> {
    let res = app.get(url).await;
    res.assert_ok();
    res.json()["categories"]
        .as_array()
        .unwrap()
        .iter()
        .flat_map(|c| c["items"].as_array().unwrap())
        .map(|i| i["name"].as_str().unwrap().to_owned())
        .collect()
}

/// P-06: mọi đường khách dùng món (menu QR bàn, menu mã chi nhánh, gửi đơn, cache) chỉ nhận món riêng Đã duyệt.
#[laravel::test]
async fn khach_chi_thay_va_goi_duoc_mon_rieng_da_duyet(app: Application) -> laravel::Result<()> {
    let (a, b) = (branch("p06-a").await, branch("p06-b").await);
    let cat = category().await;
    let manager = login(&app, "manager", &[a]).await;
    let owner = login(&app, "owner", &[]).await;

    // Mỗi chi nhánh một phiên bàn mở.
    for (branch, code) in [(a, "p06-a"), (b, "p06-b")] {
        db::query!("INSERT INTO areas (branch_id, name, name_key, sort) VALUES ({branch}, 'A', 'a', 1)")
            .insert()
            .await?;
        let area = db::query!("SELECT id FROM areas WHERE branch_id = {branch}")
            .scalar::<i64>()
            .await?;
        db::query!(
            "INSERT INTO tables (branch_id, area_id, name, name_key, seats, qr_token, active) \
             VALUES ({branch}, {area}, 'B1', 'b1', 4, {code}, 1)"
        )
        .insert()
        .await?;
        let table = db::query!("SELECT id FROM tables WHERE branch_id = {branch}")
            .scalar::<i64>()
            .await?;
        db::query!(
            "INSERT INTO table_sessions (branch_id, table_id, token, status, opened_at) \
             VALUES ({branch}, {table}, {code}, 'open', NOW())"
        )
        .insert()
        .await?;
    }

    let res = post(&app, &manager, format!("/branches/{a}/own-items"), item(cat, "Bún cá")).await;
    res.assert_status(201);
    let id = res.json()["id"].as_i64().unwrap();
    let url = format!("/branches/{a}/own-items/{id}");

    let menus = ["/api/customer/sessions/p06-a/menu", "/api/customer/branches/p06-a/menu"];
    let order = |token: &str, key: &str| {
        app.post(format!("/api/customer/sessions/{token}/orders"))
            .json(json!({"idempotency_key": key, "lines": [{"item_id": id, "qty": 1}]}))
    };
    // Khách không thấy, không gọi được (kể cả khi biết id món).
    let blocked = async |key: &str| {
        for menu in menus {
            assert!(menu_names(&app, menu).await.is_empty(), "{key}: {menu}");
        }
        let res = order("p06-a", key).await;
        res.assert_status(422);
        assert!(res.json().to_string().contains("unavailable"), "{key}");
    };

    blocked("p06-draft-01").await;
    post(&app, &manager, format!("{url}/submit"), json!({}))
        .await
        .assert_ok();
    blocked("p06-pending-1").await;
    post(&app, &owner, format!("{url}/reject"), json!({"reason": "Giá cao"}))
        .await
        .assert_ok();
    blocked("p06-rejected1").await;
    post(&app, &manager, format!("{url}/submit"), json!({}))
        .await
        .assert_ok();

    // Menu rỗng vừa được cache ở trên; duyệt qua API phải xóa cache ngay.
    post(&app, &owner, format!("{url}/approve"), json!({}))
        .await
        .assert_ok();
    for menu in menus {
        assert_eq!(menu_names(&app, menu).await, ["Bún cá"], "{menu}");
    }
    order("p06-a", "p06-approved1").await.assert_status(201);

    // Chi nhánh khác: không thấy, không gọi được dù món đã duyệt.
    assert!(menu_names(&app, "/api/customer/sessions/p06-b/menu").await.is_empty());
    order("p06-b", "p06-other-001").await.assert_status(422);
    Ok(())
}

//! C-16: tạo món mới áp dụng cho tất cả hoặc một số chi nhánh (`POST /menu/items` với `branch_ids`).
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

async fn login_as(app: &Application, role: &str) -> laravel::Result<TestResponse> {
    let email = format!("{role}@sora.test");
    create!(User {
        name: "Người thử",
        email: email.clone(),
        password: "secret-pass",
        role: role
    })
    .await?;
    let response = app
        .post("/auth/login")
        .json(json!({"login": email, "password": "secret-pass"}))
        .await;
    response.assert_ok();
    Ok(response)
}

async fn category(app: &Application, owner: &TestResponse, name: &str) -> i64 {
    let res = app
        .post("/menu/categories")
        .with_cookies_from(owner)
        .header("Accept", "application/json")
        .json(json!({"name": name}))
        .await;
    res.assert_status(201);
    res.json()["id"].as_i64().unwrap()
}

async fn post(app: &Application, owner: &TestResponse, body: Value) -> TestResponse {
    app.post("/menu/items")
        .with_cookies_from(owner)
        .header("Accept", "application/json")
        .json(body)
        .await
}

fn item(cat: i64, name: &str) -> Value {
    json!({"category_id": cat, "name": name, "price": 55000, "station": "kitchen"})
}

async fn overrides_count(item_id: i64) -> i64 {
    db::query!("SELECT COUNT(*) FROM branch_item_overrides WHERE item_id = {item_id}")
        .scalar::<i64>()
        .await
        .unwrap()
        .unwrap_or(0)
}

#[laravel::test]
async fn mac_dinh_ap_dung_tat_ca_chi_nhanh(app: Application) -> laravel::Result<()> {
    let a = branch("c16-all-a").await;
    let b = branch("c16-all-b").await;
    let owner = login_as(&app, "owner").await?;
    let cat = category(&app, &owner, "Món nước").await;

    let res = post(&app, &owner, item(cat, "Phở bò")).await;
    res.assert_status(201);
    let id = res.json()["id"].as_i64().unwrap();
    assert_eq!(overrides_count(id).await, 0);
    assert!(for_branch(a).await?.iter().any(|i| i.id == id));
    assert!(for_branch(b).await?.iter().any(|i| i.id == id));

    // Gửi tường minh null hoặc đủ mọi chi nhánh cũng không tạo ghi đè nào.
    let mut null_scope = item(cat, "Bún bò");
    null_scope["branch_ids"] = Value::Null;
    let res = post(&app, &owner, null_scope).await;
    res.assert_status(201);
    let null_id = res.json()["id"].as_i64().unwrap();
    assert_eq!(overrides_count(null_id).await, 0);

    let mut all_scope = item(cat, "Mì quảng");
    all_scope["branch_ids"] = json!([a, b]);
    let res = post(&app, &owner, all_scope).await;
    res.assert_status(201);
    let all_id = res.json()["id"].as_i64().unwrap();
    assert_eq!(overrides_count(all_id).await, 0);
    Ok(())
}

#[laravel::test]
async fn chi_ap_dung_cho_chi_nhanh_duoc_chon(app: Application) -> laravel::Result<()> {
    let a = branch("c16-one-a").await;
    let b = branch("c16-one-b").await;
    let owner = login_as(&app, "owner").await?;
    let cat = category(&app, &owner, "Món nước").await;

    let mut body = item(cat, "Phở bò");
    body["branch_ids"] = json!([a]);
    let res = post(&app, &owner, body).await;
    res.assert_status(201);
    let id = res.json()["id"].as_i64().unwrap();

    assert!(for_branch(a).await?.iter().any(|i| i.id == id));
    assert!(!for_branch(b).await?.iter().any(|i| i.id == id));
    assert_eq!(overrides_count(id).await, 1);

    let list = app
        .get(format!("/branches/{b}/item-overrides"))
        .with_cookies_from(&owner)
        .header("Accept", "application/json")
        .await;
    list.assert_ok();
    let rows = list.json();
    let row = rows
        .as_array()
        .unwrap()
        .iter()
        .find(|r| r["item_id"] == id)
        .expect("chi nhánh B phải có ghi đè tắt bán");
    assert_eq!(row["enabled"], false);

    let audits = db::query!("SELECT COUNT(*) FROM audit_logs WHERE action = 'menu_item.create' AND entity_id = {id}")
        .scalar::<i64>()
        .await?
        .unwrap_or(0);
    assert_eq!(audits, 1);
    Ok(())
}

#[laravel::test]
async fn danh_sach_chi_nhanh_sai_bi_tu_choi(app: Application) -> laravel::Result<()> {
    let a = branch("c16-bad-a").await;
    let owner = login_as(&app, "owner").await?;
    let cat = category(&app, &owner, "Món nước").await;
    let before = db::query!("SELECT COUNT(*) FROM menu_items")
        .scalar::<i64>()
        .await?
        .unwrap_or(0);

    for (n, bad) in [json!([]), json!([a, 999_999]), json!(["1"]), json!("1")]
        .into_iter()
        .enumerate()
    {
        let mut body = item(cat, &format!("Món sai {n}"));
        body["branch_ids"] = bad;
        let res = post(&app, &owner, body).await;
        res.assert_status(422);
        assert!(
            res.json()["errors"]["branch_ids"].as_array().is_some(),
            "phải báo lỗi ở trường branch_ids"
        );
    }
    let after = db::query!("SELECT COUNT(*) FROM menu_items")
        .scalar::<i64>()
        .await?
        .unwrap_or(0);
    assert_eq!(before, after);
    Ok(())
}

#[laravel::test]
async fn chi_owner_duoc_tao_mon_theo_chi_nhanh(app: Application) -> laravel::Result<()> {
    let a = branch("c16-role-a").await;
    let manager = login_as(&app, "manager").await?;
    // Tạo danh mục bằng owner trước để manager chỉ kiểm quyền route.
    let owner = login_as(&app, "owner").await?;
    let cat = category(&app, &owner, "Món nước").await;
    let mut body = item(cat, "Phở bò");
    body["branch_ids"] = json!([a]);
    post(&app, &manager, body).await.assert_status(403);
    Ok(())
}

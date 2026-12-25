//! P-08: thông báo món chờ duyệt / kết quả duyệt qua kênh `user.{id}`.
use app::events::{OwnItemDecided, OwnItemPending};
use app::models::User;
use laravel::broadcast;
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

async fn login(app: &Application, role: &str, email: &str, branches: &[i64]) -> (TestResponse, i64) {
    let user = create!(User {
        name: "Người thử",
        email: email.to_string(),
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
    (response, user.id)
}

async fn post(app: &Application, who: &TestResponse, url: String, body: Value) -> TestResponse {
    app.post(url)
        .with_cookies_from(who)
        .header("Accept", "application/json")
        .json(body)
        .await
}

fn item(cat: i64, name: &str) -> Value {
    json!({"category_id": cat, "name": name, "price": 55000, "station": "kitchen"})
}

#[laravel::test]
async fn gui_duyet_bao_moi_owner_qua_kenh_rieng(app: Application) -> laravel::Result<()> {
    let a = branch("p08-a").await;
    let cat = category().await;
    let (manager, _) = login(&app, "manager", "manager-p08a@sora.test", &[a]).await;
    let (_owner1, owner1_id) = login(&app, "owner", "owner-p08a@sora.test", &[]).await;
    let (_owner2, owner2_id) = login(&app, "owner", "owner-p08b@sora.test", &[]).await;

    let res = post(&app, &manager, format!("/branches/{a}/own-items"), item(cat, "Bún cá")).await;
    res.assert_status(201);
    let id = res.json()["id"].as_i64().unwrap();

    let broadcasts = broadcast::fake();
    let res = post(
        &app,
        &manager,
        format!("/branches/{a}/own-items/{id}/submit"),
        json!({}),
    )
    .await;
    res.assert_ok();

    broadcasts.assert_broadcasted_times::<OwnItemPending>(2);
    broadcasts.assert_broadcasted_where::<OwnItemPending>(|event| {
        event.channels == [format!("private-user.{owner1_id}")]
            && event.payload["item_id"] == id
            && event.payload["item_name"] == "Bún cá"
            && event.payload["branch_id"] == a
    });
    broadcasts
        .assert_broadcasted_where::<OwnItemPending>(|event| event.channels == [format!("private-user.{owner2_id}")]);
    Ok(())
}

#[laravel::test]
async fn tu_choi_bao_ket_qua_cho_nguoi_da_gui(app: Application) -> laravel::Result<()> {
    let a = branch("p08-c").await;
    let cat = category().await;
    let (manager, manager_id) = login(&app, "manager", "manager-p08c@sora.test", &[a]).await;
    let (owner, _) = login(&app, "owner", "owner-p08c@sora.test", &[]).await;

    let res = post(
        &app,
        &manager,
        format!("/branches/{a}/own-items"),
        item(cat, "Chè khúc bạch"),
    )
    .await;
    res.assert_status(201);
    let id = res.json()["id"].as_i64().unwrap();
    post(
        &app,
        &manager,
        format!("/branches/{a}/own-items/{id}/submit"),
        json!({}),
    )
    .await
    .assert_ok();

    let broadcasts = broadcast::fake();
    let res = post(
        &app,
        &owner,
        format!("/branches/{a}/own-items/{id}/reject"),
        json!({"reason": "Thiếu ảnh món"}),
    )
    .await;
    res.assert_ok();

    broadcasts.assert_broadcasted_times::<OwnItemDecided>(1);
    broadcasts.assert_broadcasted_where::<OwnItemDecided>(|event| {
        event.channels == [format!("private-user.{manager_id}")]
            && event.payload["item_id"] == id
            && event.payload["status"] == "rejected"
            && event.payload["reject_reason"] == "Thiếu ảnh món"
    });
    Ok(())
}

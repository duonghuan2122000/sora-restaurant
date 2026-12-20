//! RT-08: đổi menu → phát `MenuChanged` lên kênh công khai `branch.{id}.menu` (BR-01).
use app::events::MenuChanged;
use app::models::User;
use laravel::broadcast;
use laravel::db;
use laravel::model::create;
use laravel::testing::TestResponse;
use laravel::testing::prelude::*;
use serde_json::json;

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

async fn shared_item(name: &str) -> i64 {
    db::query!("INSERT INTO categories (name, name_key, sort, visible, created_at, updated_at) VALUES ('Nước', 'nước', 1, 1, NOW(), NOW())")
        .insert()
        .await
        .ok();
    let cat: i64 = db::query!("SELECT id FROM categories WHERE name_key = 'nước' AND branch_id IS NULL")
        .scalar::<i64>()
        .await
        .unwrap()
        .unwrap();
    let key = name.to_lowercase();
    db::query!(
        "INSERT INTO menu_items (category_id, name, name_key, price, station, status, sort, created_at, updated_at) \
         VALUES ({cat}, {name}, {key}, 30000, 'bar', 'on_sale', 1, NOW(), NOW())"
    )
    .insert()
    .await
    .unwrap();
    db::query!("SELECT id FROM menu_items WHERE name_key = {key}")
        .scalar::<i64>()
        .await
        .unwrap()
        .unwrap()
}

async fn login_as(app: &Application, role: &str, branches: &[i64]) -> TestResponse {
    let email = format!("{role}@sora.test");
    create!(User {
        name: "Người thử",
        email: email.clone(),
        password: "secret-pass",
        role: role
    })
    .await
    .unwrap();
    let user_id: i64 = db::query!("SELECT id FROM users WHERE email = {email}")
        .scalar::<i64>()
        .await
        .unwrap()
        .unwrap();
    for b in branches {
        db::query!("INSERT INTO user_branches (user_id, branch_id) VALUES ({user_id}, {b})")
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

async fn set_sold_out(
    app: &Application,
    s: &TestResponse,
    branch: i64,
    item: i64,
    body: serde_json::Value,
) -> TestResponse {
    app.put(format!("/branches/{branch}/sold-out/{item}"))
        .with_cookies_from(s)
        .header("Accept", "application/json")
        .json(body)
        .await
}

fn channels(fake: &broadcast::BroadcastFake) -> Vec<String> {
    let mut all: Vec<String> = fake
        .broadcasted::<MenuChanged>()
        .iter()
        .flat_map(|b| b.channels.clone())
        .collect();
    all.sort();
    all
}

#[laravel::test]
async fn het_mon_chi_bao_chi_nhanh_do_va_doi_gia_chung_bao_moi_chi_nhanh(app: Application) {
    let (a, b) = (branch("rt08-a").await, branch("rt08-b").await);
    db::query!("UPDATE branches SET status = 'active'")
        .update()
        .await
        .unwrap();
    let item = shared_item("Trà").await;
    let owner = login_as(&app, "owner", &[]).await;

    let fake = broadcast::fake();
    set_sold_out(&app, &owner, a, item, json!({"sold_out": true}))
        .await
        .assert_ok();
    assert_eq!(channels(&fake), [format!("branch.{a}.menu")]);
    let sent = fake.broadcasted::<MenuChanged>();
    assert_eq!(sent[0].name, "MenuChanged");
    assert_eq!(sent[0].payload, json!({"branch_id": a}));

    let fake = broadcast::fake();
    app.put(format!("/menu/items/{item}/base-price"))
        .with_cookies_from(&owner)
        .header("Accept", "application/json")
        .json(json!({"price": 35000}))
        .await
        .assert_ok();
    let mut expected = vec![format!("branch.{a}.menu"), format!("branch.{b}.menu")];
    expected.sort();
    assert_eq!(channels(&fake), expected);

    // Đọc hoặc ghi bị từ chối không phát.
    let fake = broadcast::fake();
    set_sold_out(&app, &owner, a, 999_999, json!({"sold_out": true}))
        .await
        .assert_status(404);
    app.get(format!("/branches/{a}/sold-out"))
        .with_cookies_from(&owner)
        .header("Accept", "application/json")
        .await
        .assert_ok();
    assert!(channels(&fake).is_empty());
}

#[laravel::test]
async fn tu_mo_ban_lai_cung_bao_menu(_app: Application) {
    let a = branch("rt08-c").await;
    let item = shared_item("Cà phê").await;
    db::query!(
        "INSERT INTO branch_item_overrides (branch_id, item_id, sold_out, reopen_next_day, created_at, updated_at) \
         VALUES ({a}, {item}, 1, 1, NOW(), NOW())"
    )
    .insert()
    .await
    .unwrap();
    let fake = broadcast::fake();

    app::console::reopen_sold_out().await.unwrap();

    assert_eq!(channels(&fake), [format!("branch.{a}.menu")]);
}

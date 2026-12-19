//! E-09: khung giờ bán riêng theo chi nhánh (`/branches/{branch}/item-hours`).
use app::models::User;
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

async fn shared_item(name: &str, from: Option<&str>, to: Option<&str>) -> i64 {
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
        "INSERT INTO menu_items (category_id, name, name_key, price, station, status, time_from, time_to, sort, created_at, updated_at) \
         VALUES ({cat}, {name}, {key}, 30000, 'bar', 'on_sale', {from}, {to}, 1, NOW(), NOW())"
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

async fn put_hours(
    app: &Application,
    s: &TestResponse,
    branch: i64,
    item: i64,
    body: serde_json::Value,
) -> TestResponse {
    app.put(format!("/branches/{branch}/item-hours/{item}"))
        .with_cookies_from(s)
        .header("Accept", "application/json")
        .json(body)
        .await
}

async fn reset(app: &Application, s: &TestResponse, branch: i64, item: i64) -> TestResponse {
    app.delete(format!("/branches/{branch}/item-hours/{item}"))
        .with_cookies_from(s)
        .header("Accept", "application/json")
        .await
}

async fn list(app: &Application, s: &TestResponse, branch: i64) -> TestResponse {
    app.get(format!("/branches/{branch}/item-hours"))
        .with_cookies_from(s)
        .header("Accept", "application/json")
        .await
}

#[laravel::test]
async fn dat_khung_gio_rieng_roi_tro_ve_chung(app: Application) -> laravel::Result<()> {
    let a = branch("ih-a").await;
    let b = branch("ih-b").await;
    let item = shared_item("Bánh mì", None, None).await;
    let owner = login_as(&app, "owner", &[]).await;

    put_hours(&app, &owner, a, item, json!({"time_from": "06:00", "time_to": "10:00"}))
        .await
        .assert_ok()
        .assert_json_path("time_from", "06:00")
        .assert_json_path("time_to", "10:00")
        .assert_json_path("base_time_from", serde_json::Value::Null);
    assert_eq!(list(&app, &owner, a).await.json().as_array().unwrap().len(), 1);
    assert!(list(&app, &owner, b).await.json().as_array().unwrap().is_empty());

    reset(&app, &owner, a, item).await.assert_ok();
    assert!(list(&app, &owner, a).await.json().as_array().unwrap().is_empty());
    let logs = db::query!("SELECT COUNT(*) FROM audit_logs WHERE action = 'branch_item.hours'")
        .scalar::<i64>()
        .await?
        .unwrap_or(0);
    assert_eq!(logs, 2);
    Ok(())
}

#[laravel::test]
async fn khung_gio_qua_nua_dem_va_tra_ve_gio_chung(app: Application) -> laravel::Result<()> {
    let q1 = branch("ih-midnight").await;
    let item = shared_item("Cháo", Some("06:00"), Some("10:00")).await;
    let owner = login_as(&app, "owner", &[]).await;

    put_hours(
        &app,
        &owner,
        q1,
        item,
        json!({"time_from": "18:00", "time_to": "02:00"}),
    )
    .await
    .assert_ok()
    .assert_json_path("base_time_from", "06:00")
    .assert_json_path("base_time_to", "10:00");
    reset(&app, &owner, q1, item).await.assert_ok();
    let menu = app::services::effective_menu::for_branch(q1).await?;
    let got = menu.iter().find(|m| m.id == item).unwrap();
    assert_eq!(got.window.clone(), Some(("06:00".to_owned(), "10:00".to_owned())));
    Ok(())
}

#[laravel::test]
async fn manager_chi_chi_nhanh_minh_va_staff_bi_chan(app: Application) -> laravel::Result<()> {
    let mine = branch("ih-mine").await;
    let other = branch("ih-other").await;
    let item = shared_item("Cà phê", None, None).await;
    let manager = login_as(&app, "manager", &[mine]).await;
    put_hours(
        &app,
        &manager,
        mine,
        item,
        json!({"time_from": "07:00", "time_to": "09:00"}),
    )
    .await
    .assert_ok();
    put_hours(
        &app,
        &manager,
        other,
        item,
        json!({"time_from": "07:00", "time_to": "09:00"}),
    )
    .await
    .assert_status(403);
    reset(&app, &manager, other, item).await.assert_status(403);

    let staff = login_as(&app, "staff", &[mine]).await;
    put_hours(
        &app,
        &staff,
        mine,
        item,
        json!({"time_from": "07:00", "time_to": "09:00"}),
    )
    .await
    .assert_status(403);
    Ok(())
}

#[laravel::test]
async fn tu_choi_gio_sai_va_mon_khong_ton_tai(app: Application) -> laravel::Result<()> {
    let q1 = branch("ih-validate").await;
    let item = shared_item("Chanh", None, None).await;
    let owner = login_as(&app, "owner", &[]).await;

    put_hours(&app, &owner, q1, item, json!({"time_from": "x", "time_to": "10:00"}))
        .await
        .assert_status(422);
    put_hours(
        &app,
        &owner,
        q1,
        item,
        json!({"time_from": "06:00", "time_to": "06:00"}),
    )
    .await
    .assert_status(422);
    put_hours(&app, &owner, q1, item, json!({"time_from": "06:00"}))
        .await
        .assert_status(422);
    put_hours(
        &app,
        &owner,
        q1,
        999_999,
        json!({"time_from": "06:00", "time_to": "10:00"}),
    )
    .await
    .assert_status(404);
    Ok(())
}

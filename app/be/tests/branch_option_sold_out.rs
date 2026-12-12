//! E-07: hết tùy chọn theo chi nhánh (`/branches/{branch}/option-sold-out`).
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

async fn option(name: &str) -> i64 {
    db::query!("INSERT INTO option_groups (name, min_select, max_select, created_at, updated_at) VALUES ('g', 0, 1, NOW(), NOW())")
        .insert()
        .await
        .unwrap();
    let g: i64 = db::query!("SELECT MAX(id) FROM option_groups")
        .scalar::<i64>()
        .await
        .unwrap()
        .unwrap();
    db::query!("INSERT INTO options (group_id, name, price_delta, created_at, updated_at) VALUES ({g}, {name}, 5000, NOW(), NOW())")
        .insert()
        .await
        .unwrap();
    db::query!("SELECT MAX(id) FROM options")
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

async fn set(app: &Application, s: &TestResponse, branch: i64, option: i64, body: serde_json::Value) -> TestResponse {
    app.put(format!("/branches/{branch}/option-sold-out/{option}"))
        .with_cookies_from(s)
        .header("Accept", "application/json")
        .json(body)
        .await
}

async fn list(app: &Application, s: &TestResponse, branch: i64) -> TestResponse {
    app.get(format!("/branches/{branch}/option-sold-out"))
        .with_cookies_from(s)
        .header("Accept", "application/json")
        .await
}

#[laravel::test]
async fn staff_bao_het_tuy_chon_roi_mo_lai(app: Application) -> laravel::Result<()> {
    let q1 = branch("oso-q1").await;
    let opt = option("Trân châu").await;
    let staff = login_as(&app, "staff", &[q1]).await;

    set(&app, &staff, q1, opt, json!({"sold_out": true}))
        .await
        .assert_ok()
        .assert_json_path("sold_out", true);
    assert_eq!(list(&app, &staff, q1).await.json().as_array().unwrap().len(), 1);

    set(&app, &staff, q1, opt, json!({"sold_out": false})).await.assert_ok();
    assert!(list(&app, &staff, q1).await.json().as_array().unwrap().is_empty());
    Ok(())
}

#[laravel::test]
async fn tach_theo_chi_nhanh_va_kiem_tra_quyen(app: Application) -> laravel::Result<()> {
    let a = branch("oso-a").await;
    let b = branch("oso-b").await;
    let opt = option("Thạch").await;
    let kitchen = login_as(&app, "kitchen", &[a]).await;

    set(&app, &kitchen, a, opt, json!({"sold_out": true})).await.assert_ok();
    set(&app, &kitchen, b, opt, json!({"sold_out": true}))
        .await
        .assert_status(403);
    let owner_email = login_as(&app, "owner", &[]).await;
    assert!(list(&app, &owner_email, b).await.json().as_array().unwrap().is_empty());
    Ok(())
}

#[laravel::test]
async fn tu_choi_gia_tri_sai_va_tuy_chon_khong_ton_tai(app: Application) -> laravel::Result<()> {
    let q1 = branch("oso-validate").await;
    let opt = option("Kem").await;
    let owner = login_as(&app, "owner", &[]).await;

    set(&app, &owner, q1, opt, json!({"sold_out": "yes"}))
        .await
        .assert_status(422);
    set(&app, &owner, q1, 999_999, json!({"sold_out": true}))
        .await
        .assert_status(404);
    Ok(())
}

#[laravel::test]
async fn staff_doc_duoc_danh_sach_nhom_tuy_chon(app: Application) -> laravel::Result<()> {
    let q1 = branch("oso-q1").await;
    option("Trân châu").await;
    let staff = login_as(&app, "staff", &[q1]).await;
    let res = app
        .get(format!("/branches/{q1}/option-groups"))
        .with_cookies_from(&staff)
        .header("Accept", "application/json")
        .await;
    res.assert_ok();
    assert_eq!(res.json().as_array().unwrap().len(), 1);
    Ok(())
}

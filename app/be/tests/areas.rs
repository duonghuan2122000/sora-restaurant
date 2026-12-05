//! D-01: API khu vực của chi nhánh (`/branches/{branch}/areas`), Owner + Manager.
use app::models::User;
use laravel::db;
use laravel::model::create;
use laravel::testing::TestResponse;
use laravel::testing::prelude::*;
use serde_json::{Value, json};

async fn branch(code: &str) -> laravel::Result<i64> {
    db::query!("INSERT INTO branches (code, name) VALUES ({code}, {code})")
        .insert()
        .await?;
    let row = db::query!("SELECT id FROM branches WHERE code = {code}")
        .select_one()
        .await?
        .expect("vừa tạo chi nhánh");
    row.try_get("id")
}

/// Đăng nhập với `role`; `branches` là các chi nhánh được giao.
async fn login_as(app: &Application, role: &str, branches: &[i64]) -> laravel::Result<TestResponse> {
    let email = format!("{role}@sora.test");
    let user = create!(User {
        name: "Người thử",
        email: email.clone(),
        password: "secret-pass",
        role: role
    })
    .await?;
    for branch_id in branches {
        db::query!("INSERT INTO user_branches (user_id, branch_id) VALUES ({user.id}, {branch_id})")
            .insert()
            .await?;
    }
    let response = app
        .post("/auth/login")
        .json(json!({"login": email, "password": "secret-pass"}))
        .await;
    response.assert_ok();
    Ok(response)
}

async fn list(app: &Application, s: &TestResponse, branch: i64) -> TestResponse {
    app.get(format!("/branches/{branch}/areas"))
        .with_cookies_from(s)
        .header("Accept", "application/json")
        .await
}

async fn add(app: &Application, s: &TestResponse, branch: i64, name: &str) -> TestResponse {
    app.post(format!("/branches/{branch}/areas"))
        .with_cookies_from(s)
        .header("Accept", "application/json")
        .json(json!({"name": name}))
        .await
}

fn names(response: &TestResponse) -> Vec<Value> {
    response
        .json()
        .as_array()
        .unwrap()
        .iter()
        .map(|a| a["name"].clone())
        .collect()
}

#[laravel::test]
async fn manager_them_xem_khu_vuc_theo_thu_tu(app: Application) -> laravel::Result<()> {
    let a = branch("sora-a").await?;
    let manager = login_as(&app, "manager", &[a]).await?;

    add(&app, &manager, a, "  Tầng 1 ")
        .await
        .assert_status(201)
        .assert_json_path("name", "Tầng 1")
        .assert_json_path("sort", 1);
    add(&app, &manager, a, "Sân vườn")
        .await
        .assert_status(201)
        .assert_json_path("sort", 2);

    let response = list(&app, &manager, a).await;
    response.assert_ok();
    assert_eq!(names(&response), vec![json!("Tầng 1"), json!("Sân vườn")]);
    Ok(())
}

#[laravel::test]
async fn validate_ten_va_trung_ten_trong_chi_nhanh(app: Application) -> laravel::Result<()> {
    let (a, b) = (branch("sora-a").await?, branch("sora-b").await?);
    let owner = login_as(&app, "owner", &[]).await?;
    add(&app, &owner, a, "Tầng 1").await.assert_status(201);

    add(&app, &owner, a, "tầng 1").await.assert_status(422);
    add(&app, &owner, a, "   ").await.assert_status(422);
    add(&app, &owner, a, &"a".repeat(61)).await.assert_status(422);
    // Khác chi nhánh thì được dùng lại tên.
    add(&app, &owner, b, "Tầng 1").await.assert_status(201);
    Ok(())
}

#[laravel::test]
async fn doi_ten_va_khong_dung_khu_vuc_chi_nhanh_khac(app: Application) -> laravel::Result<()> {
    let (a, b) = (branch("sora-a").await?, branch("sora-b").await?);
    let owner = login_as(&app, "owner", &[]).await?;
    let first = add(&app, &owner, a, "Tầng 1").await.json()["id"].as_i64().unwrap();
    let second = add(&app, &owner, a, "Sân vườn").await.json()["id"].as_i64().unwrap();

    let renamed = app
        .put(format!("/branches/{a}/areas/{first}"))
        .with_cookies_from(&owner)
        .header("Accept", "application/json")
        .json(json!({"name": "Tầng trệt"}))
        .await;
    renamed.assert_ok().assert_json_path("name", "Tầng trệt");

    // Đổi sang tên đã có → 422; giữ nguyên tên của chính nó → được.
    let clash = app
        .put(format!("/branches/{a}/areas/{first}"))
        .with_cookies_from(&owner)
        .header("Accept", "application/json")
        .json(json!({"name": "sân vườn"}))
        .await;
    clash.assert_status(422);
    let same = app
        .put(format!("/branches/{a}/areas/{second}"))
        .with_cookies_from(&owner)
        .header("Accept", "application/json")
        .json(json!({"name": "Sân vườn"}))
        .await;
    same.assert_ok();

    // Khu vực của chi nhánh A gọi qua chi nhánh B → 404.
    let wrong = app
        .put(format!("/branches/{b}/areas/{first}"))
        .with_cookies_from(&owner)
        .header("Accept", "application/json")
        .json(json!({"name": "X"}))
        .await;
    wrong.assert_status(404);
    Ok(())
}

#[laravel::test]
async fn sap_xep_lai_thu_tu(app: Application) -> laravel::Result<()> {
    let (a, b) = (branch("sora-a").await?, branch("sora-b").await?);
    let manager = login_as(&app, "manager", &[a]).await?;
    let mut ids = Vec::new();
    for name in ["Một", "Hai", "Ba"] {
        ids.push(add(&app, &manager, a, name).await.json()["id"].as_i64().unwrap());
    }

    let reorder = |body: Value| {
        app.post(format!("/branches/{a}/areas/reorder"))
            .with_cookies_from(&manager)
            .header("Accept", "application/json")
            .json(body)
    };

    let ok = reorder(json!({"ids": [ids[2], ids[0], ids[1]]})).await;
    ok.assert_ok();
    assert_eq!(names(&ok), vec![json!("Ba"), json!("Một"), json!("Hai")]);
    assert_eq!(names(&list(&app, &manager, a).await), names(&ok));

    // Thiếu, thừa, lặp hoặc không phải số → 422 và thứ tự giữ nguyên.
    reorder(json!({"ids": [ids[0], ids[1]]})).await.assert_status(422);
    reorder(json!({"ids": [ids[0], ids[0], ids[1]]}))
        .await
        .assert_status(422);
    reorder(json!({"ids": [ids[0], ids[1], ids[2], 999_999]}))
        .await
        .assert_status(422);
    reorder(json!({"ids": "x"})).await.assert_status(422);
    assert_eq!(
        names(&list(&app, &manager, a).await),
        vec![json!("Ba"), json!("Một"), json!("Hai")]
    );

    // Khu vực chi nhánh khác không lọt vào danh sách.
    let other = db_area(b, "Khác").await?;
    reorder(json!({"ids": [ids[0], ids[1], ids[2], other]}))
        .await
        .assert_status(422);
    Ok(())
}

async fn db_area(branch: i64, name: &str) -> laravel::Result<i64> {
    db::query!("INSERT INTO areas (branch_id, name, name_key, sort) VALUES ({branch}, {name}, {name}, 1)")
        .insert()
        .await?;
    let row = db::query!("SELECT id FROM areas WHERE branch_id = {branch} AND name = {name}")
        .select_one()
        .await?
        .expect("vừa tạo khu vực");
    row.try_get("id")
}

#[laravel::test]
async fn xoa_khu_vuc_va_ghi_nhat_ky(app: Application) -> laravel::Result<()> {
    let a = branch("sora-a").await?;
    let manager = login_as(&app, "manager", &[a]).await?;
    let id = add(&app, &manager, a, "Tầng 1").await.json()["id"].as_i64().unwrap();

    app.delete(format!("/branches/{a}/areas/{id}"))
        .with_cookies_from(&manager)
        .header("Accept", "application/json")
        .await
        .assert_status(204);
    assert!(list(&app, &manager, a).await.json().as_array().unwrap().is_empty());

    app.delete(format!("/branches/{a}/areas/{id}"))
        .with_cookies_from(&manager)
        .header("Accept", "application/json")
        .await
        .assert_status(404);

    let logged = db::query!("SELECT action FROM audit_logs WHERE entity = 'area' AND branch_id = {a} ORDER BY id")
        .select()
        .await?;
    let actions: Vec<String> = logged.iter().map(|r| r.try_get("action").unwrap()).collect();
    assert_eq!(actions, vec!["area.create", "area.delete"]);
    Ok(())
}

#[laravel::test]
async fn quyen_chi_nhanh_va_vai_tro(app: Application) -> laravel::Result<()> {
    let (a, b) = (branch("sora-a").await?, branch("sora-b").await?);
    let manager = login_as(&app, "manager", &[a]).await?;

    // Manager chi nhánh A đọc/ghi chi nhánh B → 403.
    list(&app, &manager, b).await.assert_status(403);
    add(&app, &manager, b, "Tầng 1").await.assert_status(403);

    // Owner: chi nhánh không tồn tại → 404.
    let owner = login_as(&app, "owner", &[]).await?;
    list(&app, &owner, 999_999).await.assert_status(404);
    list(&app, &owner, b).await.assert_ok();
    Ok(())
}

#[laravel::test]
async fn staff_kitchen_va_khach_bi_tu_choi(app: Application) -> laravel::Result<()> {
    let a = branch("sora-a").await?;
    for role in ["staff", "kitchen"] {
        let session = login_as(&app, role, &[a]).await?;
        list(&app, &session, a).await.assert_status(403);
        add(&app, &session, a, "Tầng 1").await.assert_status(403);
    }
    app.get(format!("/branches/{a}/areas"))
        .header("Accept", "application/json")
        .await
        .assert_status(401);
    Ok(())
}

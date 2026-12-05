//! B-03: API danh sách / tạo / sửa chi nhánh.
use app::models::User;
use laravel::db;
use laravel::model::create;
use laravel::testing::TestResponse;
use laravel::testing::prelude::*;
use serde_json::{Value, json};

async fn user(role: &str) -> laravel::Result<User> {
    create!(User {
        name: "Người thử",
        email: format!("{role}@sora.test"),
        password: "secret-pass",
        role: role
    })
    .await
}

async fn login(app: &Application, user: &User) -> TestResponse {
    let response = app
        .post("/auth/login")
        .json(json!({"login": user.email, "password": "secret-pass"}))
        .await;
    response.assert_ok();
    response
}

async fn login_as(app: &Application, role: &str) -> laravel::Result<TestResponse> {
    let user = user(role).await?;
    Ok(login(app, &user).await)
}

async fn insert_branch(code: &str, name: &str) -> laravel::Result<i64> {
    db::query!("INSERT INTO branches (code, name) VALUES ({code}, {name})")
        .insert()
        .await?;
    let row = db::query!("SELECT id FROM branches WHERE code = {code}")
        .select_one()
        .await?
        .expect("vừa tạo");
    row.try_get("id")
}

async fn post(app: &Application, session: &TestResponse, body: Value) -> TestResponse {
    app.post("/branches")
        .with_cookies_from(session)
        .header("Accept", "application/json")
        .json(body)
        .await
}

async fn put(app: &Application, session: &TestResponse, id: i64, body: Value) -> TestResponse {
    app.put(format!("/branches/{id}"))
        .with_cookies_from(session)
        .header("Accept", "application/json")
        .json(body)
        .await
}

async fn get(app: &Application, session: &TestResponse, path: String) -> TestResponse {
    app.get(path)
        .with_cookies_from(session)
        .header("Accept", "application/json")
        .await
}

async fn count() -> i64 {
    db::query!("SELECT COUNT(*) FROM branches")
        .scalar::<i64>()
        .await
        .unwrap()
        .unwrap_or(0)
}

#[laravel::test]
async fn owner_tao_chi_nhanh_voi_mac_dinh_va_ghi_nhat_ky(app: Application) -> laravel::Result<()> {
    let session = login_as(&app, "owner").await?;
    post(
        &app,
        &session,
        json!({"code": "sora-q1", "name": " Sora Quận 1 ", "address": "1 Lê Lợi", "phone": "0901 234 567"}),
    )
    .await
    .assert_status(201)
    .assert_json_path("code", "sora-q1")
    .assert_json_path("name", "Sora Quận 1")
    .assert_json_path("phone", "0901234567")
    .assert_json_path("status", "active")
    .assert_json_path("auto_confirm", false)
    .assert_json_path("ordering_enabled", true);

    let logs = db::query!("SELECT COUNT(*) FROM audit_logs WHERE action = 'branch.create'")
        .scalar::<i64>()
        .await?
        .unwrap_or(0);
    assert_eq!(logs, 1);
    Ok(())
}

#[laravel::test]
async fn ma_trung_hoac_sai_dang_bi_422(app: Application) -> laravel::Result<()> {
    insert_branch("sora-q1", "Q1").await?;
    let session = login_as(&app, "owner").await?;
    for code in ["sora-q1", "Sora Q1", "sora/q1", "ab", "-sora", "quận-1", ""] {
        post(&app, &session, json!({"code": code, "name": "X"}))
            .await
            .assert_unprocessable()
            .assert_json_path("code", "validation_failed")
            .assert_json_path_where("errors.code.0", |m: String| !m.is_empty());
    }
    assert_eq!(count().await, 1);
    Ok(())
}

#[laravel::test]
async fn du_lieu_sai_khac_bi_422_theo_truong(app: Application) -> laravel::Result<()> {
    let session = login_as(&app, "owner").await?;
    for (body, field) in [
        (json!({"code": "abc", "name": ""}), "name"),
        (json!({"code": "abc", "name": "x".repeat(101)}), "name"),
        (json!({"code": "abc", "name": "A", "phone": "12"}), "phone"),
        (
            json!({"code": "abc", "name": "A", "address": "x".repeat(256)}),
            "address",
        ),
    ] {
        post(&app, &session, body)
            .await
            .assert_unprocessable()
            .assert_json_path_where(&format!("errors.{field}.0"), |m: String| !m.is_empty());
    }
    assert_eq!(count().await, 0);
    Ok(())
}

#[laravel::test]
async fn owner_sua_va_doi_ma_nhung_khong_trung_ma_nguoi_khac(app: Application) -> laravel::Result<()> {
    let a = insert_branch("sora-a", "A").await?;
    insert_branch("sora-b", "B").await?;
    let session = login_as(&app, "owner").await?;

    put(
        &app,
        &session,
        a,
        json!({"code": "sora-a", "name": "A mới", "phone": "+84901234567"}),
    )
    .await
    .assert_ok()
    .assert_json_path("name", "A mới")
    .assert_json_path("phone", "+84901234567");

    put(&app, &session, a, json!({"code": "sora-b", "name": "A"}))
        .await
        .assert_unprocessable()
        .assert_json_path_where("errors.code.0", |m: String| !m.is_empty());

    put(&app, &session, a, json!({"code": "sora-c", "name": "A", "phone": ""}))
        .await
        .assert_ok()
        .assert_json_path("code", "sora-c")
        .assert_json_path("phone", Value::Null);

    let logs = db::query!("SELECT COUNT(*) FROM audit_logs WHERE action = 'branch.update'")
        .scalar::<i64>()
        .await?
        .unwrap_or(0);
    assert_eq!(logs, 2);

    put(&app, &session, a + 999, json!({"code": "sora-z", "name": "Z"}))
        .await
        .assert_not_found();
    Ok(())
}

#[laravel::test]
async fn vai_tro_khac_owner_khong_tao_sua_duoc(app: Application) -> laravel::Result<()> {
    let a = insert_branch("sora-a", "A").await?;
    for role in ["manager", "staff", "kitchen"] {
        let session = login_as(&app, role).await?;
        post(&app, &session, json!({"code": "sora-x", "name": "X"}))
            .await
            .assert_forbidden();
        put(&app, &session, a, json!({"code": "sora-a", "name": "Hack"}))
            .await
            .assert_forbidden();
    }
    assert_eq!(count().await, 1);

    app.post("/branches")
        .header("Accept", "application/json")
        .json(json!({"code": "sora-x", "name": "X"}))
        .await
        .assert_unauthorized();
    Ok(())
}

#[laravel::test]
async fn owner_thay_tat_ca_manager_chi_thay_chi_nhanh_duoc_giao(app: Application) -> laravel::Result<()> {
    let a = insert_branch("sora-a", "A").await?;
    let b = insert_branch("sora-b", "B").await?;

    let owner = login_as(&app, "owner").await?;
    get(&app, &owner, "/branches".into())
        .await
        .assert_ok()
        .assert_json_path_where("", |list: Vec<Value>| list.len() == 2);

    let manager = user("manager").await?;
    db::query!("INSERT INTO user_branches (user_id, branch_id) VALUES ({manager.id}, {a})")
        .insert()
        .await?;
    let session = login(&app, &manager).await;
    get(&app, &session, "/branches".into())
        .await
        .assert_ok()
        .assert_json_path_where("", |list: Vec<Value>| list.len() == 1 && list[0]["code"] == "sora-a");
    get(&app, &session, format!("/branches/{a}"))
        .await
        .assert_ok()
        .assert_json_path("code", "sora-a");
    get(&app, &session, format!("/branches/{b}")).await.assert_forbidden();
    get(&app, &owner, format!("/branches/{b}"))
        .await
        .assert_ok()
        .assert_json_path("code", "sora-b");
    get(&app, &owner, format!("/branches/{}", b + 999))
        .await
        .assert_not_found();
    Ok(())
}

#[laravel::test]
async fn staff_kitchen_khach_khong_xem_duoc_danh_sach(app: Application) -> laravel::Result<()> {
    insert_branch("sora-a", "A").await?;
    for role in ["staff", "kitchen"] {
        let session = login_as(&app, role).await?;
        get(&app, &session, "/branches".into()).await.assert_forbidden();
    }
    app.get("/branches")
        .header("Accept", "application/json")
        .await
        .assert_unauthorized();
    Ok(())
}

//! A-07: danh sách / tạo / sửa nhân viên qua `/users`.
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

async fn user(name: &str, role: &str, branches: &[i64]) -> laravel::Result<User> {
    let email = format!("{name}@sora.test");
    let user = create!(User {
        name: name,
        email: email,
        password: "secret-pass",
        role: role
    })
    .await?;
    for branch_id in branches {
        db::query!("INSERT INTO user_branches (user_id, branch_id) VALUES ({user.id}, {branch_id})")
            .insert()
            .await?;
    }
    Ok(user)
}

async fn login_as(app: &Application, user: &User) -> TestResponse {
    let response = app
        .post("/auth/login")
        .json(json!({"login": user.email, "password": "secret-pass"}))
        .await;
    response.assert_ok();
    response
}

async fn get(app: &Application, session: &TestResponse, uri: &str) -> TestResponse {
    app.get(uri)
        .with_cookies_from(session)
        .header("Accept", "application/json")
        .await
}

async fn post(app: &Application, session: &TestResponse, body: Value) -> TestResponse {
    app.post("/users")
        .with_cookies_from(session)
        .header("Accept", "application/json")
        .json(body)
        .await
}

async fn patch(app: &Application, session: &TestResponse, id: impl std::fmt::Display, body: Value) -> TestResponse {
    app.patch(format!("/users/{id}"))
        .with_cookies_from(session)
        .header("Accept", "application/json")
        .json(body)
        .await
}

fn ids(response: &TestResponse) -> Vec<i64> {
    response.json()["data"]
        .as_array()
        .unwrap()
        .iter()
        .map(|u| u["id"].as_i64().unwrap())
        .collect()
}

#[laravel::test]
async fn owner_thay_moi_nguoi_manager_chi_thay_chi_nhanh_minh(app: Application) -> laravel::Result<()> {
    let (a, b) = (branch("sora-a").await?, branch("sora-b").await?);
    let owner = user("owner", "owner", &[]).await?;
    let manager = user("manager", "manager", &[a]).await?;
    let sa = user("sa", "staff", &[a]).await?;
    let sb = user("sb", "staff", &[b]).await?;
    let both = user("both", "kitchen", &[a, b]).await?;

    let session = login_as(&app, &owner).await;
    let response = get(&app, &session, "/users").await;
    response.assert_ok();
    assert_eq!(ids(&response), vec![manager.id, sa.id, sb.id, both.id]);
    let first = &response.json()["data"][0];
    assert!(first.get("password").is_none());
    assert_eq!(first["branches"][0]["code"], "sora-a");

    let session = login_as(&app, &manager).await;
    let response = get(&app, &session, "/users").await;
    assert_eq!(ids(&response), vec![manager.id, sa.id, both.id]);
    get(&app, &session, &format!("/users?branch={b}"))
        .await
        .assert_forbidden();
    Ok(())
}

#[laravel::test]
async fn loc_va_phan_trang(app: Application) -> laravel::Result<()> {
    let (a, b) = (branch("sora-a").await?, branch("sora-b").await?);
    let owner = user("owner", "owner", &[]).await?;
    let lan = user("lan", "staff", &[a]).await?;
    let bep = user("bep", "kitchen", &[b]).await?;
    let nghi = user("nghi", "staff", &[b]).await?;
    db::query!("UPDATE users SET active = 0 WHERE id = {nghi.id}")
        .update()
        .await?;
    let session = login_as(&app, &owner).await;

    assert_eq!(ids(&get(&app, &session, "/users?role=kitchen").await), vec![bep.id]);
    assert_eq!(
        ids(&get(&app, &session, &format!("/users?branch={b}")).await),
        vec![bep.id, nghi.id]
    );
    assert_eq!(ids(&get(&app, &session, "/users?active=false").await), vec![nghi.id]);
    assert_eq!(ids(&get(&app, &session, "/users?q=LAN%40sora").await), vec![lan.id]);
    assert_eq!(ids(&get(&app, &session, "/users?q=%25").await), Vec::<i64>::new());

    let page = get(&app, &session, "/users?per_page=1&page=2").await;
    assert_eq!(ids(&page), vec![bep.id]);
    let body = page.json();
    assert_eq!((body["total"].as_i64(), body["page"].as_i64()), (Some(3), Some(2)));
    Ok(())
}

#[laravel::test]
async fn staff_kitchen_va_khach_bi_chan(app: Application) -> laravel::Result<()> {
    let a = branch("sora-a").await?;
    let staff = user("staff", "staff", &[a]).await?;
    let kitchen = user("kitchen", "kitchen", &[a]).await?;

    get(&app, &login_as(&app, &staff).await, "/users")
        .await
        .assert_forbidden();
    let session = login_as(&app, &kitchen).await;
    post(&app, &session, json!({})).await.assert_forbidden();
    patch(&app, &session, staff.id, json!({"name": "x"}))
        .await
        .assert_forbidden();

    app.get("/users")
        .header("Accept", "application/json")
        .await
        .assert_unauthorized();
    Ok(())
}

#[laravel::test]
async fn owner_tao_nhan_vien_va_dang_nhap_duoc(app: Application) -> laravel::Result<()> {
    let a = branch("sora-a").await?;
    let owner = user("owner", "owner", &[]).await?;
    let session = login_as(&app, &owner).await;

    let response = post(
        &app,
        &session,
        json!({"name": " Lan ", "email": "Lan@Sora.test", "phone": "0900 000 001",
               "password": "matkhau123", "role": "staff", "branches": [a, a]}),
    )
    .await;
    response.assert_created();
    let body = response.json();
    assert_eq!(body["name"], "Lan");
    assert_eq!(body["email"], "lan@sora.test");
    assert_eq!(body["phone"], "0900000001");
    assert_eq!(body["active"], true);
    assert_eq!(body["branches"].as_array().unwrap().len(), 1);
    assert!(body.get("password").is_none());

    app.post("/auth/login")
        .json(json!({"login": "0900000001", "password": "matkhau123"}))
        .await
        .assert_ok();

    let audit = db::query!("SELECT action FROM audit_logs WHERE entity = 'user'")
        .select()
        .await?;
    assert_eq!(audit.len(), 1);
    Ok(())
}

#[laravel::test]
async fn tao_du_lieu_sai_bi_422(app: Application) -> laravel::Result<()> {
    let a = branch("sora-a").await?;
    let owner = user("owner", "owner", &[]).await?;
    user("dung", "staff", &[a]).await?;
    let session = login_as(&app, &owner).await;
    let ok =
        json!({"name": "Lan", "email": "lan@sora.test", "password": "matkhau123", "role": "staff", "branches": [a]});

    let cases = [
        ("name", json!({"name": ""})),
        ("email", json!({"email": null, "phone": null})),
        ("password", json!({"password": "ngan"})),
        ("role", json!({"role": "admin"})),
        ("role", json!({"role": "owner"})),
        ("branches", json!({"branches": []})),
        ("branches", json!({"branches": [a + 1000]})),
        ("email", json!({"email": "dung@sora.test"})),
    ];
    for (field, change) in cases {
        let mut body = ok.clone();
        for (k, v) in change.as_object().unwrap() {
            body[k] = v.clone();
        }
        let response = post(&app, &session, body).await;
        response.assert_unprocessable();
        assert!(response.json()["errors"].get(field).is_some(), "{field}");
    }
    Ok(())
}

#[laravel::test]
async fn manager_tao_bi_gioi_han(app: Application) -> laravel::Result<()> {
    let (a, b) = (branch("sora-a").await?, branch("sora-b").await?);
    let manager = user("manager", "manager", &[a]).await?;
    let session = login_as(&app, &manager).await;
    let body = |role: &str, branches: Vec<i64>, email: &str| json!({"name": "N", "email": email, "password": "matkhau123", "role": role, "branches": branches});

    post(&app, &session, body("staff", vec![a], "s@sora.test"))
        .await
        .assert_created();
    let mut kitchen = body("kitchen", vec![a], "k@sora.test");
    kitchen["stations"] = json!([{"branch_id": a, "station": "kitchen"}]);
    post(&app, &session, kitchen).await.assert_created();
    post(&app, &session, body("manager", vec![a], "m@sora.test"))
        .await
        .assert_forbidden();
    post(&app, &session, body("staff", vec![b], "x@sora.test"))
        .await
        .assert_forbidden();
    post(&app, &session, body("staff", vec![a, b], "y@sora.test"))
        .await
        .assert_forbidden();
    Ok(())
}

#[laravel::test]
async fn owner_sua_nhan_vien(app: Application) -> laravel::Result<()> {
    let (a, b) = (branch("sora-a").await?, branch("sora-b").await?);
    let owner = user("owner", "owner", &[]).await?;
    let lan = user("lan", "staff", &[a]).await?;
    let khac = user("khac", "staff", &[a]).await?;
    db::query!("UPDATE user_branches SET station = 'bar' WHERE user_id = {lan.id}")
        .update()
        .await?;
    let session = login_as(&app, &owner).await;

    // chỉ gửi tên: các trường khác giữ nguyên
    let response = patch(&app, &session, lan.id, json!({"name": "Lan B"})).await;
    response.assert_ok();
    let body = response.json();
    assert_eq!(
        (body["name"].as_str(), body["email"].as_str()),
        (Some("Lan B"), Some("lan@sora.test"))
    );
    assert_eq!(body["branches"][0]["station"], "bar");

    // đổi vai trò + chi nhánh, thêm phone; giữ nguyên email của chính mình không bị coi là trùng
    let response = patch(
        &app,
        &session,
        lan.id,
        json!({"role": "manager", "branches": [a, b], "phone": "0911", "email": "lan@sora.test"}),
    )
    .await;
    response.assert_ok();
    let body = response.json();
    assert_eq!(body["role"], "manager");
    assert_eq!(body["branches"].as_array().unwrap().len(), 2);
    assert_eq!(body["branches"][0]["station"], "bar");

    // trùng với người khác, hết cách đăng nhập, vai trò lạ
    patch(&app, &session, lan.id, json!({"email": khac.email}))
        .await
        .assert_unprocessable();
    patch(&app, &session, lan.id, json!({"email": null, "phone": null}))
        .await
        .assert_unprocessable();
    patch(&app, &session, lan.id, json!({"role": "owner"}))
        .await
        .assert_unprocessable();
    patch(&app, &session, lan.id, json!({"branches": []}))
        .await
        .assert_unprocessable();

    // không đụng active/mật khẩu; không tìm thấy; tài khoản owner
    patch(
        &app,
        &session,
        lan.id,
        json!({"active": false, "password": "doimatkhau1"}),
    )
    .await
    .assert_ok();
    let row = db::query!("SELECT active FROM users WHERE id = {lan.id}")
        .select_one()
        .await?
        .unwrap();
    assert!(row.try_get::<bool>("active")?);
    patch(&app, &session, lan.id + 1000, json!({"name": "x"}))
        .await
        .assert_not_found();
    patch(&app, &session, owner.id, json!({"name": "x"}))
        .await
        .assert_forbidden();

    let audit = db::query!("SELECT id FROM audit_logs WHERE action = 'user.update'")
        .select()
        .await?;
    assert!(audit.len() >= 2);
    Ok(())
}

#[laravel::test]
async fn manager_sua_dung_pham_vi(app: Application) -> laravel::Result<()> {
    let (a, b, c) = (
        branch("sora-a").await?,
        branch("sora-b").await?,
        branch("sora-c").await?,
    );
    let manager = user("manager", "manager", &[a, b]).await?;
    let trong = user("trong", "staff", &[a, c]).await?;
    let ngoai = user("ngoai", "staff", &[c]).await?;
    let owner = user("owner", "owner", &[a]).await?;
    let session = login_as(&app, &manager).await;

    patch(&app, &session, ngoai.id, json!({"name": "x"}))
        .await
        .assert_forbidden();
    patch(&app, &session, ngoai.id + 1000, json!({"name": "x"}))
        .await
        .assert_forbidden();
    patch(&app, &session, owner.id, json!({"name": "x"}))
        .await
        .assert_forbidden();
    patch(&app, &session, trong.id, json!({"role": "manager"}))
        .await
        .assert_forbidden();
    patch(&app, &session, trong.id, json!({"branches": [c]}))
        .await
        .assert_forbidden();

    // đổi phần trong phạm vi (a → b), phần ngoài (c) giữ nguyên
    let response = patch(&app, &session, trong.id, json!({"name": "Trong", "branches": [b]})).await;
    response.assert_ok();
    let codes: Vec<String> = response.json()["branches"]
        .as_array()
        .unwrap()
        .iter()
        .map(|x| x["code"].as_str().unwrap().to_owned())
        .collect();
    assert_eq!(codes, vec!["sora-b", "sora-c"]);

    // gửi cùng vai trò hiện tại không bị coi là đổi vai trò
    patch(&app, &session, trong.id, json!({"role": "staff"}))
        .await
        .assert_ok();
    Ok(())
}

fn kitchen_body(email: &str, branches: Vec<i64>, stations: Value) -> Value {
    json!({"name": "Bep", "email": email, "password": "matkhau123", "role": "kitchen",
           "branches": branches, "stations": stations})
}

#[laravel::test]
async fn tao_bep_phai_co_mot_chi_nhanh_va_tram(app: Application) -> laravel::Result<()> {
    let (a, b) = (branch("sora-a").await?, branch("sora-b").await?);
    let owner = user("owner", "owner", &[]).await?;
    let session = login_as(&app, &owner).await;

    let response = post(
        &app,
        &session,
        kitchen_body("k1@sora.test", vec![a], json!([{"branch_id": a, "station": "bar"}])),
    )
    .await;
    response.assert_created();
    assert_eq!(response.json()["branches"][0]["station"], "bar");

    let cases = [
        ("stations", kitchen_body("k2@sora.test", vec![a], json!([]))),
        (
            "stations",
            kitchen_body("k3@sora.test", vec![a], json!([{"branch_id": a, "station": "xyz"}])),
        ),
        (
            "stations",
            kitchen_body("k4@sora.test", vec![a], json!([{"branch_id": b, "station": "bar"}])),
        ),
        (
            "branches",
            kitchen_body(
                "k5@sora.test",
                vec![a, b],
                json!([{"branch_id": a, "station": "bar"}, {"branch_id": b, "station": "bar"}]),
            ),
        ),
    ];
    for (field, body) in cases {
        let response = post(&app, &session, body).await;
        response.assert_unprocessable();
        assert!(response.json()["errors"].get(field).is_some(), "{field}");
    }

    // trạm chỉ dành cho bếp
    let mut staff = kitchen_body("s1@sora.test", vec![a], json!([{"branch_id": a, "station": "bar"}]));
    staff["role"] = json!("staff");
    let response = post(&app, &session, staff).await;
    response.assert_unprocessable();
    assert!(response.json()["errors"].get("stations").is_some());
    Ok(())
}

#[laravel::test]
async fn manager_tao_va_sua_tram_bep_trong_pham_vi(app: Application) -> laravel::Result<()> {
    let (a, b) = (branch("sora-a").await?, branch("sora-b").await?);
    let manager = user("manager", "manager", &[a]).await?;
    let bep_a = user("bepa", "kitchen", &[a]).await?;
    let bep_b = user("bepb", "kitchen", &[b]).await?;
    let session = login_as(&app, &manager).await;

    post(
        &app,
        &session,
        kitchen_body("k1@sora.test", vec![a], json!([{"branch_id": a, "station": "kitchen"}])),
    )
    .await
    .assert_created();
    // tạo ở chi nhánh ngoài phạm vi, tạo manager/owner, trạm ngoài phạm vi
    post(
        &app,
        &session,
        kitchen_body("k2@sora.test", vec![b], json!([{"branch_id": b, "station": "bar"}])),
    )
    .await
    .assert_forbidden();
    for role in ["manager", "owner"] {
        let mut body = kitchen_body("m@sora.test", vec![a], json!([]));
        body["role"] = json!(role);
        post(&app, &session, body).await.assert_forbidden();
    }

    // đổi trạm trong phạm vi; không gửi trạm thì giữ nguyên
    let response = patch(
        &app,
        &session,
        bep_a.id,
        json!({"stations": [{"branch_id": a, "station": "bar"}]}),
    )
    .await;
    response.assert_ok();
    assert_eq!(response.json()["branches"][0]["station"], "bar");
    let response = patch(&app, &session, bep_a.id, json!({"name": "Bếp A"})).await;
    response.assert_ok();
    assert_eq!(response.json()["branches"][0]["station"], "bar");

    // trạm lạ → 422; ngoài phạm vi → 403; đổi vai trò → 403
    patch(
        &app,
        &session,
        bep_a.id,
        json!({"stations": [{"branch_id": a, "station": "xyz"}]}),
    )
    .await
    .assert_unprocessable();
    patch(
        &app,
        &session,
        bep_b.id,
        json!({"stations": [{"branch_id": b, "station": "bar"}]}),
    )
    .await
    .assert_forbidden();
    patch(&app, &session, bep_a.id, json!({"role": "staff"}))
        .await
        .assert_forbidden();
    Ok(())
}

#[laravel::test]
async fn doi_vai_tro_va_chi_nhanh_cua_bep_xu_ly_tram(app: Application) -> laravel::Result<()> {
    let (a, b) = (branch("sora-a").await?, branch("sora-b").await?);
    let owner = user("owner", "owner", &[]).await?;
    let lan = user("lan", "staff", &[a]).await?;
    let session = login_as(&app, &owner).await;

    // staff → kitchen cần trạm
    patch(&app, &session, lan.id, json!({"role": "kitchen"}))
        .await
        .assert_unprocessable();
    let response = patch(
        &app,
        &session,
        lan.id,
        json!({"role": "kitchen", "stations": [{"branch_id": a, "station": "counter"}]}),
    )
    .await;
    response.assert_ok();
    assert_eq!(response.json()["branches"][0]["station"], "counter");

    // đổi chi nhánh phải chọn lại trạm; nhiều chi nhánh bị từ chối
    patch(&app, &session, lan.id, json!({"branches": [b]}))
        .await
        .assert_unprocessable();
    patch(&app, &session, lan.id, json!({"branches": [a, b]}))
        .await
        .assert_unprocessable();
    let response = patch(
        &app,
        &session,
        lan.id,
        json!({"branches": [b], "stations": [{"branch_id": b, "station": "bar"}]}),
    )
    .await;
    response.assert_ok();
    assert_eq!(response.json()["branches"][0]["station"], "bar");

    // kitchen → staff xóa trạm
    let response = patch(&app, &session, lan.id, json!({"role": "staff"})).await;
    response.assert_ok();
    assert!(response.json()["branches"][0]["station"].is_null());
    Ok(())
}

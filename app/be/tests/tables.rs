//! D-03: API bàn của chi nhánh (`/branches/{branch}/tables`), Owner + Manager, token QR ngẫu nhiên.
use app::models::User;
use laravel::db;
use laravel::model::create;
use laravel::testing::TestResponse;
use laravel::testing::prelude::*;
use serde_json::json;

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

async fn area(branch_id: i64, name: &str) -> laravel::Result<i64> {
    let key = name.to_lowercase();
    db::query!(
        "INSERT INTO areas (branch_id, name, name_key, sort, created_at, updated_at) \
         VALUES ({branch_id}, {name}, {key}, 1, NOW(), NOW())"
    )
    .insert()
    .await?;
    let row = db::query!("SELECT id FROM areas WHERE branch_id = {branch_id} AND name_key = {key}")
        .select_one()
        .await?
        .expect("vừa tạo khu vực");
    row.try_get("id")
}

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

async fn add(app: &Application, s: &TestResponse, branch: i64, body: serde_json::Value) -> TestResponse {
    app.post(format!("/branches/{branch}/tables"))
        .with_cookies_from(s)
        .header("Accept", "application/json")
        .json(body)
        .await
}

async fn list(app: &Application, s: &TestResponse, branch: i64) -> TestResponse {
    app.get(format!("/branches/{branch}/tables"))
        .with_cookies_from(s)
        .header("Accept", "application/json")
        .await
}

#[laravel::test]
async fn tao_ban_sinh_token_ngau_nhien_duy_nhat(app: Application) -> laravel::Result<()> {
    let a = branch("sora-a").await?;
    let area_id = area(a, "Tầng 1").await?;
    let manager = login_as(&app, "manager", &[a]).await?;

    let first = add(
        &app,
        &manager,
        a,
        json!({"name": "  B01 ", "area_id": area_id, "seats": 6}),
    )
    .await;
    first
        .assert_status(201)
        .assert_json_path("name", "B01")
        .assert_json_path("seats", 6)
        .assert_json_path("active", true);
    let second = add(&app, &manager, a, json!({"name": "B02", "area_id": area_id})).await;
    second.assert_status(201).assert_json_path("seats", 4);

    let (t1, t2) = (
        first.json()["qr_token"].as_str().unwrap().to_owned(),
        second.json()["qr_token"].as_str().unwrap().to_owned(),
    );
    assert!(t1.len() >= 12 && t2.len() >= 12);
    assert_ne!(t1, t2);

    // Client không chọn được token.
    let forced = add(
        &app,
        &manager,
        a,
        json!({"name": "B03", "area_id": area_id, "qr_token": "abc"}),
    )
    .await;
    forced.assert_status(201);
    assert_ne!(forced.json()["qr_token"], "abc");

    let all = list(&app, &manager, a).await;
    all.assert_ok();
    assert_eq!(all.json().as_array().unwrap().len(), 3);
    Ok(())
}

#[laravel::test]
async fn validate_ten_khu_vuc_va_so_ghe(app: Application) -> laravel::Result<()> {
    let (a, b) = (branch("sora-a").await?, branch("sora-b").await?);
    let (area_a, area_b) = (area(a, "Tầng 1").await?, area(b, "Tầng 1").await?);
    let owner = login_as(&app, "owner", &[]).await?;
    add(&app, &owner, a, json!({"name": "B01", "area_id": area_a}))
        .await
        .assert_status(201);

    // Trùng tên (không phân biệt hoa/thường) trong cùng chi nhánh → 422; chi nhánh khác thì được.
    add(&app, &owner, a, json!({"name": "b01", "area_id": area_a}))
        .await
        .assert_status(422);
    add(&app, &owner, b, json!({"name": "B01", "area_id": area_b}))
        .await
        .assert_status(201);

    add(&app, &owner, a, json!({"name": "  ", "area_id": area_a}))
        .await
        .assert_status(422);
    add(&app, &owner, a, json!({"name": "x".repeat(31), "area_id": area_a}))
        .await
        .assert_status(422);
    add(&app, &owner, a, json!({"name": "B09"})).await.assert_status(422);
    // Khu vực của chi nhánh khác → 422.
    add(&app, &owner, a, json!({"name": "B09", "area_id": area_b}))
        .await
        .assert_status(422);
    add(&app, &owner, a, json!({"name": "B09", "area_id": area_a, "seats": 0}))
        .await
        .assert_status(422);
    add(&app, &owner, a, json!({"name": "B09", "area_id": area_a, "seats": 101}))
        .await
        .assert_status(422);
    Ok(())
}

#[laravel::test]
async fn sua_giu_token_va_khong_dung_ban_chi_nhanh_khac(app: Application) -> laravel::Result<()> {
    let (a, b) = (branch("sora-a").await?, branch("sora-b").await?);
    let area_a = area(a, "Tầng 1").await?;
    let owner = login_as(&app, "owner", &[]).await?;
    let created = add(&app, &owner, a, json!({"name": "B01", "area_id": area_a})).await;
    let id = created.json()["id"].as_i64().unwrap();
    let token = created.json()["qr_token"].as_str().unwrap().to_owned();
    add(&app, &owner, a, json!({"name": "B02", "area_id": area_a}))
        .await
        .assert_status(201);

    let put = |branch: i64, body: serde_json::Value| {
        app.put(format!("/branches/{branch}/tables/{id}"))
            .with_cookies_from(&owner)
            .header("Accept", "application/json")
            .json(body)
    };
    let updated = put(
        a,
        json!({"name": "Bàn VIP", "seats": 8, "active": false, "qr_token": "hack"}),
    )
    .await;
    updated
        .assert_ok()
        .assert_json_path("name", "Bàn VIP")
        .assert_json_path("seats", 8)
        .assert_json_path("active", false)
        .assert_json_path("qr_token", token.as_str());

    // Đổi sang tên đã có → 422; giữ tên của chính nó → được.
    put(a, json!({"name": "b02"})).await.assert_status(422);
    put(a, json!({"name": "Bàn VIP"})).await.assert_ok();
    // Bàn của chi nhánh A gọi qua chi nhánh B → 404.
    put(b, json!({"name": "X"})).await.assert_status(404);
    Ok(())
}

#[laravel::test]
async fn xoa_ban_va_khu_vuc_con_ban_bi_chan(app: Application) -> laravel::Result<()> {
    let a = branch("sora-a").await?;
    let area_id = area(a, "Tầng 1").await?;
    let owner = login_as(&app, "owner", &[]).await?;
    let id = add(&app, &owner, a, json!({"name": "B01", "area_id": area_id}))
        .await
        .json()["id"]
        .as_i64()
        .unwrap();

    let blocked = app
        .delete(format!("/branches/{a}/areas/{area_id}"))
        .with_cookies_from(&owner)
        .header("Accept", "application/json")
        .await;
    blocked.assert_status(409);

    app.delete(format!("/branches/{a}/tables/{id}"))
        .with_cookies_from(&owner)
        .header("Accept", "application/json")
        .await
        .assert_status(204);
    app.delete(format!("/branches/{a}/areas/{area_id}"))
        .with_cookies_from(&owner)
        .header("Accept", "application/json")
        .await
        .assert_status(204);

    let actions: Vec<String> = db::query!("SELECT action FROM audit_logs WHERE entity = 'table' ORDER BY id")
        .select()
        .await?
        .iter()
        .map(|row| row.try_get("action"))
        .collect::<laravel::Result<_>>()?;
    assert_eq!(actions, vec!["table.create", "table.delete"]);
    Ok(())
}

#[laravel::test]
async fn phan_quyen_vai_tro_va_chi_nhanh(app: Application) -> laravel::Result<()> {
    let (a, b) = (branch("sora-a").await?, branch("sora-b").await?);
    let area_a = area(a, "Tầng 1").await?;
    let manager = login_as(&app, "manager", &[a]).await?;

    list(&app, &manager, b).await.assert_status(403);
    add(&app, &manager, b, json!({"name": "B01", "area_id": area_a}))
        .await
        .assert_status(403);

    for role in ["staff", "kitchen"] {
        let session = login_as(&app, role, &[a]).await?;
        list(&app, &session, a).await.assert_status(403);
        add(&app, &session, a, json!({"name": "B01", "area_id": area_a}))
            .await
            .assert_status(403);
    }
    app.get(format!("/branches/{a}/tables"))
        .header("Accept", "application/json")
        .await
        .assert_status(401);
    Ok(())
}

async fn bulk(app: &Application, s: &TestResponse, branch: i64, body: serde_json::Value) -> TestResponse {
    app.post(format!("/branches/{branch}/tables/bulk"))
        .with_cookies_from(s)
        .header("Accept", "application/json")
        .json(body)
        .await
}

#[laravel::test]
async fn tao_hang_loat_ca_lo_hoac_khong_ban_nao(app: Application) -> laravel::Result<()> {
    let (a, b) = (branch("sora-a").await?, branch("sora-b").await?);
    let (area_a, area_b) = (area(a, "Tầng 1").await?, area(b, "Tầng 1").await?);
    let manager = login_as(&app, "manager", &[a]).await?;
    let owner = login_as(&app, "owner", &[]).await?;

    // Lô hợp lệ 20 bàn: 201, giữ thứ tự tên, mỗi bàn token riêng ≥ 12 ký tự.
    let names: Vec<String> = (1..=20).map(|i| format!("B{i:02}")).collect();
    let created = bulk(&app, &manager, a, json!({"area_id": area_a, "names": names})).await;
    created.assert_status(201);
    let rows = created.json().as_array().unwrap().clone();
    assert_eq!(rows.len(), 20);
    assert_eq!(rows[0]["name"], "B01");
    let tokens: std::collections::HashSet<String> = rows
        .iter()
        .map(|r| r["qr_token"].as_str().unwrap().to_owned())
        .collect();
    assert_eq!(tokens.len(), 20);
    assert!(tokens.iter().all(|t| t.len() >= 12));

    // Trùng với bàn đã có: 422 nêu đúng tên, không tạo thêm bàn nào.
    let taken = bulk(&app, &manager, a, json!({"area_id": area_a, "names": ["B21", "b05"]})).await;
    taken.assert_status(422);
    assert!(taken.text().contains("b05"), "{}", taken.text());
    assert_eq!(list(&app, &manager, a).await.json().as_array().unwrap().len(), 20);

    // Trùng trong chính lô, tên lỗi, khu vực khác chi nhánh, thiếu names: 422, không ghi gì.
    bulk(&app, &manager, a, json!({"area_id": area_a, "names": ["X1", "x1"]}))
        .await
        .assert_status(422);
    bulk(&app, &manager, a, json!({"area_id": area_a, "names": ["X2", "  "]}))
        .await
        .assert_status(422);
    bulk(&app, &manager, a, json!({"area_id": area_b, "names": ["X3"]}))
        .await
        .assert_status(422);
    bulk(&app, &manager, a, json!({"area_id": area_a}))
        .await
        .assert_status(422);
    assert_eq!(list(&app, &manager, a).await.json().as_array().unwrap().len(), 20);

    // Manager không được gán chi nhánh b → 403.
    bulk(&app, &manager, b, json!({"area_id": area_b, "names": ["B01"]}))
        .await
        .assert_status(403);

    // Owner tạo được ở chi nhánh b, tên giống chi nhánh a vẫn hợp lệ.
    bulk(&app, &owner, b, json!({"area_id": area_b, "names": ["B01", "B02"]}))
        .await
        .assert_status(201);
    Ok(())
}

async fn rotate(app: &Application, s: &TestResponse, branch: i64, id: i64) -> TestResponse {
    app.post(format!("/branches/{branch}/tables/{id}/rotate-qr"))
        .with_cookies_from(s)
        .header("Accept", "application/json")
        .await
}

#[laravel::test]
async fn doi_qr_sinh_token_moi_va_ghi_nhat_ky(app: Application) -> laravel::Result<()> {
    let a = branch("sora-a").await?;
    let area_a = area(a, "Tầng 1").await?;
    let manager = login_as(&app, "manager", &[a]).await?;
    let created = add(&app, &manager, a, json!({"name": "B01", "area_id": area_a})).await;
    let id = created.json()["id"].as_i64().unwrap();
    let old_token = created.json()["qr_token"].as_str().unwrap().to_owned();

    let rotated = rotate(&app, &manager, a, id).await;
    rotated.assert_ok().assert_json_path("name", "B01");
    let new_token = rotated.json()["qr_token"].as_str().unwrap().to_owned();
    assert_ne!(old_token, new_token);
    assert!(new_token.len() >= 12);

    // Token cũ không còn gắn với bàn nào.
    let still_old = db::query!("SELECT id FROM tables WHERE qr_token = {old_token}")
        .select()
        .await?;
    assert!(still_old.is_empty());

    let actions: Vec<String> = db::query!("SELECT action FROM audit_logs WHERE entity = 'table' ORDER BY id")
        .select()
        .await?
        .iter()
        .map(|row| row.try_get("action"))
        .collect::<laravel::Result<_>>()?;
    assert_eq!(actions, vec!["table.create", "table.rotate_qr"]);
    Ok(())
}

#[laravel::test]
async fn doi_qr_khong_cho_chi_nhanh_khac_va_ban_khong_ton_tai(app: Application) -> laravel::Result<()> {
    let (a, b) = (branch("sora-a").await?, branch("sora-b").await?);
    let area_a = area(a, "Tầng 1").await?;
    let owner = login_as(&app, "owner", &[]).await?;
    let manager_a = login_as(&app, "manager", &[a]).await?;
    let id = add(&app, &owner, a, json!({"name": "B01", "area_id": area_a}))
        .await
        .json()["id"]
        .as_i64()
        .unwrap();

    // Manager không được giao chi nhánh b (bàn thuộc chi nhánh a nhưng gọi qua chi nhánh b) → 403.
    rotate(&app, &manager_a, b, id).await.assert_status(403);
    // Owner gọi qua chi nhánh b nhưng bàn thuộc chi nhánh a (không tồn tại trong b) → 404.
    rotate(&app, &owner, b, id).await.assert_status(404);
    // Bàn không tồn tại trong chính chi nhánh a.
    rotate(&app, &owner, a, id + 1000).await.assert_status(404);

    for role in ["staff", "kitchen"] {
        let session = login_as(&app, role, &[a]).await?;
        rotate(&app, &session, a, id).await.assert_status(403);
    }
    Ok(())
}

//! C-04: API tạo/sửa/xem món (`/menu/items`), chỉ Owner, validate theo bảng 4.2.
use app::models::User;
use laravel::db;
use laravel::model::create;
use laravel::testing::TestResponse;
use laravel::testing::prelude::*;
use serde_json::{Value, json};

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

async fn put(app: &Application, owner: &TestResponse, id: i64, body: Value) -> TestResponse {
    app.put(&format!("/menu/items/{id}"))
        .with_cookies_from(owner)
        .header("Accept", "application/json")
        .json(body)
        .await
}

fn item(cat: i64, name: &str) -> Value {
    json!({"category_id": cat, "name": name, "price": 55000, "station": "kitchen"})
}

async fn create_ok(app: &Application, owner: &TestResponse, body: Value) -> i64 {
    let res = post(app, owner, body).await;
    res.assert_status(201);
    res.json()["id"].as_i64().unwrap()
}

#[laravel::test]
async fn tao_mon_va_xem_lai(app: Application) -> laravel::Result<()> {
    let owner = login_as(&app, "owner").await?;
    let cat = category(&app, &owner, "Món nước").await;

    let res = post(&app, &owner, item(cat, "  Phở bò ")).await;
    res.assert_status(201)
        .assert_json_path("name", "Phở bò")
        .assert_json_path("price", 55000)
        .assert_json_path("status", "on_sale")
        .assert_json_path("sort", 1);
    let id = res.json()["id"].as_i64().unwrap();

    let second = post(&app, &owner, item(cat, "Bún bò")).await;
    second.assert_status(201).assert_json_path("sort", 2);

    app.get(&format!("/menu/items/{id}"))
        .with_cookies_from(&owner)
        .header("Accept", "application/json")
        .await
        .assert_ok()
        .assert_json_path("name", "Phở bò");
    app.get("/menu/items/999999")
        .with_cookies_from(&owner)
        .header("Accept", "application/json")
        .await
        .assert_status(404);

    let audits = db::query!("SELECT COUNT(*) FROM audit_logs WHERE action = 'menu_item.create'")
        .scalar::<i64>()
        .await?
        .unwrap_or(0);
    assert_eq!(audits, 2);
    Ok(())
}

#[laravel::test]
async fn ten_rong_hoac_qua_80_ky_tu_bi_tu_choi(app: Application) -> laravel::Result<()> {
    let owner = login_as(&app, "owner").await?;
    let cat = category(&app, &owner, "A").await;
    post(&app, &owner, item(cat, "   ")).await.assert_status(422);
    post(&app, &owner, item(cat, &"ố".repeat(81))).await.assert_status(422);
    post(&app, &owner, item(cat, &"ố".repeat(80))).await.assert_status(201);
    let mut no_name = item(cat, "x");
    no_name.as_object_mut().unwrap().remove("name");
    post(&app, &owner, no_name).await.assert_status(422);
    Ok(())
}

#[laravel::test]
async fn trung_ten_trong_danh_muc(app: Application) -> laravel::Result<()> {
    let owner = login_as(&app, "owner").await?;
    let a = category(&app, &owner, "A").await;
    let b = category(&app, &owner, "B").await;
    let id = create_ok(&app, &owner, item(a, "Phở bò")).await;

    post(&app, &owner, item(a, "phở BÒ")).await.assert_status(422);
    post(&app, &owner, item(b, "Phở bò")).await.assert_status(201);

    let other = create_ok(&app, &owner, item(a, "Bún")).await;
    put(&app, &owner, other, json!({"name": "PHỞ BÒ"}))
        .await
        .assert_status(422);
    // Giữ nguyên tên của chính nó không bị coi là trùng.
    put(&app, &owner, id, json!({"name": "Phở bò", "price": 60000}))
        .await
        .assert_ok()
        .assert_json_path("price", 60000);

    // Chuyển sang danh mục có tên trùng bị từ chối.
    put(&app, &owner, id, json!({"category_id": b}))
        .await
        .assert_status(422);

    // Tên món đã xóa mềm dùng lại được.
    app::services::menu_items::soft_delete(id).await?;
    post(&app, &owner, item(a, "Phở bò")).await.assert_status(201);
    Ok(())
}

#[laravel::test]
async fn gia_lam_tron_va_kiem_tra_kieu(app: Application) -> laravel::Result<()> {
    let owner = login_as(&app, "owner").await?;
    let cat = category(&app, &owner, "A").await;
    let with = |name: &str, price: Value| json!({"category_id": cat, "name": name, "price": price, "station": "bar"});

    post(&app, &owner, with("a", json!(55400)))
        .await
        .assert_status(201)
        .assert_json_path("price", 55000);
    post(&app, &owner, with("b", json!(55500)))
        .await
        .assert_status(201)
        .assert_json_path("price", 56000);
    post(&app, &owner, with("c", json!(0)))
        .await
        .assert_status(201)
        .assert_json_path("price", 0);
    for (n, bad) in [json!(-1000), json!(1.5), json!("55000"), json!(null)]
        .into_iter()
        .enumerate()
    {
        post(&app, &owner, with(&format!("bad{n}"), bad))
            .await
            .assert_status(422);
    }
    Ok(())
}

#[laravel::test]
async fn gia_goc_phai_lon_hon_gia_ban(app: Application) -> laravel::Result<()> {
    let owner = login_as(&app, "owner").await?;
    let cat = category(&app, &owner, "A").await;
    let mut body = item(cat, "Phở");
    body["compare_price"] = json!(55000);
    post(&app, &owner, body.clone()).await.assert_status(422);
    body["compare_price"] = json!(40000);
    post(&app, &owner, body.clone()).await.assert_status(422);
    body["compare_price"] = json!(70000);
    let res = post(&app, &owner, body).await;
    res.assert_status(201).assert_json_path("compare_price", 70000);
    let id = res.json()["id"].as_i64().unwrap();

    // Chỉ sửa giá bán lên bằng giá gốc đã lưu → từ chối (kiểm trên dữ liệu đã gộp).
    put(&app, &owner, id, json!({"price": 70000})).await.assert_status(422);
    // Xóa giá gốc bằng null.
    put(&app, &owner, id, json!({"price": 70000, "compare_price": null}))
        .await
        .assert_ok()
        .assert_json_path("compare_price", Value::Null);
    Ok(())
}

#[laravel::test]
async fn mo_ta_toi_da_300_ky_tu(app: Application) -> laravel::Result<()> {
    let owner = login_as(&app, "owner").await?;
    let cat = category(&app, &owner, "A").await;
    let mut body = item(cat, "Phở");
    body["description"] = json!("ố".repeat(301));
    post(&app, &owner, body.clone()).await.assert_status(422);
    body["description"] = json!("ố".repeat(300));
    post(&app, &owner, body).await.assert_status(201);
    Ok(())
}

#[laravel::test]
async fn gia_tri_ngoai_danh_sach_va_danh_muc_sai(app: Application) -> laravel::Result<()> {
    let owner = login_as(&app, "owner").await?;
    let cat = category(&app, &owner, "A").await;
    for (field, bad) in [
        ("station", json!("garage")),
        ("status", json!("deleted")),
        ("labels", json!(["hot"])),
        ("labels", json!(["spicy", "spicy"])),
        ("time_from", json!("25:00")),
        ("category_id", json!(999999)),
    ] {
        let mut body = item(cat, "Phở");
        body[field] = bad;
        post(&app, &owner, body).await.assert_status(422);
    }
    let mut ok = item(cat, "Phở");
    ok["labels"] = json!(["spicy", "veg"]);
    ok["status"] = json!("hidden");
    ok["time_from"] = json!("18:00");
    ok["time_to"] = json!("02:00");
    post(&app, &owner, ok)
        .await
        .assert_status(201)
        .assert_json_path("labels", json!(["spicy", "veg"]))
        .assert_json_path("status", "hidden")
        .assert_json_path("time_to", "02:00");
    Ok(())
}

#[laravel::test]
async fn sua_tung_phan_chuyen_danh_muc_va_audit(app: Application) -> laravel::Result<()> {
    let owner = login_as(&app, "owner").await?;
    let a = category(&app, &owner, "A").await;
    let b = category(&app, &owner, "B").await;
    create_ok(&app, &owner, item(b, "Có sẵn")).await;
    let id = create_ok(&app, &owner, item(a, "Phở")).await;

    put(&app, &owner, id, json!({"category_id": b, "station": "bar"}))
        .await
        .assert_ok()
        .assert_json_path("category_id", b)
        .assert_json_path("station", "bar")
        .assert_json_path("name", "Phở")
        .assert_json_path("price", 55000)
        .assert_json_path("sort", 2);
    put(&app, &owner, 999999, json!({"name": "x"})).await.assert_status(404);

    let audits = db::query!("SELECT COUNT(*) FROM audit_logs WHERE action = 'menu_item.update'")
        .scalar::<i64>()
        .await?
        .unwrap_or(0);
    assert_eq!(audits, 1);
    Ok(())
}

#[laravel::test]
async fn chi_owner_duoc_dung(app: Application) -> laravel::Result<()> {
    let owner = login_as(&app, "owner").await?;
    let cat = category(&app, &owner, "A").await;
    let id = create_ok(&app, &owner, item(cat, "Phở")).await;

    app.post("/menu/items")
        .header("Accept", "application/json")
        .json(item(cat, "X"))
        .await
        .assert_status(401);

    let manager = login_as(&app, "manager").await?;
    post(&app, &manager, item(cat, "Y")).await.assert_status(403);
    put(&app, &manager, id, json!({"price": 1000})).await.assert_status(403);
    app.get(&format!("/menu/items/{id}"))
        .with_cookies_from(&manager)
        .header("Accept", "application/json")
        .await
        .assert_status(403);
    Ok(())
}

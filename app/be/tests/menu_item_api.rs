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
    app.put(format!("/menu/items/{id}"))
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

    app.get(format!("/menu/items/{id}"))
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

/// C-15: nhân bản món (cả nhóm tùy chọn gắn vào, C-11).
#[laravel::test]
async fn nhan_ban_mon_sao_du_thuoc_tinh_va_nhom_tuy_chon(app: Application) -> laravel::Result<()> {
    let owner = login_as(&app, "owner").await?;
    let cat = category(&app, &owner, "Đồ uống").await;
    let mut body = item(cat, "Trà sữa");
    body["compare_price"] = json!(60000);
    body["description"] = json!("Trà sữa trân châu");
    body["labels"] = json!(["new", "best"]);
    body["status"] = json!("sold_out");
    let id = create_ok(&app, &owner, body).await;

    let group_x = app
        .post("/menu/option-groups")
        .with_cookies_from(&owner)
        .header("Accept", "application/json")
        .json(json!({"name": "Mức đường", "min_select": 1, "max_select": 1}))
        .await
        .json()["id"]
        .as_i64()
        .unwrap();
    let group_y = app
        .post("/menu/option-groups")
        .with_cookies_from(&owner)
        .header("Accept", "application/json")
        .json(json!({"name": "Mức đá", "min_select": 1, "max_select": 1}))
        .await
        .json()["id"]
        .as_i64()
        .unwrap();
    app.post(format!("/menu/items/{id}/option-groups"))
        .with_cookies_from(&owner)
        .header("Accept", "application/json")
        .json(json!({"group_id": group_x}))
        .await
        .assert_status(201);
    app.post(format!("/menu/items/{id}/option-groups"))
        .with_cookies_from(&owner)
        .header("Accept", "application/json")
        .json(json!({"group_id": group_y}))
        .await
        .assert_status(201);

    let res = app
        .post(format!("/menu/items/{id}/duplicate"))
        .with_cookies_from(&owner)
        .header("Accept", "application/json")
        .await;
    res.assert_status(201)
        .assert_json_path("name", "Trà sữa (bản sao)")
        .assert_json_path("price", 55000)
        .assert_json_path("compare_price", 60000)
        .assert_json_path("description", "Trà sữa trân châu")
        .assert_json_path("labels", json!(["new", "best"]))
        .assert_json_path("status", "on_sale")
        .assert_json_path("category_id", cat);
    let new_id = res.json()["id"].as_i64().unwrap();
    assert_ne!(new_id, id);

    let groups = app
        .get(format!("/menu/items/{new_id}/option-groups"))
        .with_cookies_from(&owner)
        .header("Accept", "application/json")
        .await;
    groups
        .assert_ok()
        .assert_json_path("0.id", group_x)
        .assert_json_path("1.id", group_y);

    let audits = db::query!("SELECT COUNT(*) FROM audit_logs WHERE action = 'menu_item.duplicate'")
        .scalar::<i64>()
        .await?
        .unwrap_or(0);
    assert_eq!(audits, 1);
    Ok(())
}

#[laravel::test]
async fn nhan_ban_mon_ten_qua_dai_bi_tu_choi(app: Application) -> laravel::Result<()> {
    let owner = login_as(&app, "owner").await?;
    let cat = category(&app, &owner, "A").await;
    let long_name = "ố".repeat(70); // 70 + " (bản sao)" (10) = 80 (vừa đủ)
    let id = create_ok(&app, &owner, item(cat, &long_name)).await;
    app.post(format!("/menu/items/{id}/duplicate"))
        .with_cookies_from(&owner)
        .header("Accept", "application/json")
        .await
        .assert_status(201);

    let too_long = "ố".repeat(71); // 71 + 10 = 81, vượt 80
    let id2 = create_ok(&app, &owner, item(cat, &too_long)).await;
    app.post(format!("/menu/items/{id2}/duplicate"))
        .with_cookies_from(&owner)
        .header("Accept", "application/json")
        .await
        .assert_status(422);
    Ok(())
}

#[laravel::test]
async fn nhan_ban_mon_da_xoa_tra_404(app: Application) -> laravel::Result<()> {
    let owner = login_as(&app, "owner").await?;
    let cat = category(&app, &owner, "A").await;
    let id = create_ok(&app, &owner, item(cat, "Phở")).await;
    app::services::menu_items::soft_delete(id).await?;

    app.post(format!("/menu/items/{id}/duplicate"))
        .with_cookies_from(&owner)
        .header("Accept", "application/json")
        .await
        .assert_status(404);
    app.post("/menu/items/999999/duplicate")
        .with_cookies_from(&owner)
        .header("Accept", "application/json")
        .await
        .assert_status(404);
    Ok(())
}

#[laravel::test]
async fn nhan_ban_mon_chi_owner_duoc_dung(app: Application) -> laravel::Result<()> {
    let owner = login_as(&app, "owner").await?;
    let cat = category(&app, &owner, "A").await;
    let id = create_ok(&app, &owner, item(cat, "Phở")).await;

    app.post(format!("/menu/items/{id}/duplicate"))
        .header("Accept", "application/json")
        .await
        .assert_status(401);

    let manager = login_as(&app, "manager").await?;
    app.post(format!("/menu/items/{id}/duplicate"))
        .with_cookies_from(&manager)
        .header("Accept", "application/json")
        .await
        .assert_status(403);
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
    app.get(format!("/menu/items/{id}"))
        .with_cookies_from(&manager)
        .header("Accept", "application/json")
        .await
        .assert_status(403);
    Ok(())
}

/// C-08: gắn ảnh vào món (tạo, sửa từng phần, xóa, từ chối URL sai, nhân bản giữ ảnh).
#[laravel::test]
async fn gan_anh_cho_mon(app: Application) -> laravel::Result<()> {
    let owner = login_as(&app, "owner").await?;
    let cat = category(&app, &owner, "A").await;
    let url = "https://cdn.sora.test/uploads/item/123e4567-e89b-42d3-a456-426614174000.webp";

    // Không gửi ảnh → không có ảnh.
    let plain = post(&app, &owner, item(cat, "Không ảnh")).await;
    plain.assert_status(201).assert_json_path("image_url", Value::Null);

    // Tạo món có ảnh (cắt khoảng trắng thừa).
    let mut body = item(cat, "Phở ảnh");
    body["image_url"] = json!(format!(" {url} "));
    let res = post(&app, &owner, body).await;
    res.assert_status(201).assert_json_path("image_url", url);
    let id = res.json()["id"].as_i64().unwrap();

    // Sửa trường khác → giữ ảnh cũ; sửa ảnh mới → thay.
    put(&app, &owner, id, json!({"price": 60000}))
        .await
        .assert_ok()
        .assert_json_path("image_url", url);
    let other = "http://localhost:3900/sora-public/uploads/item/abc.webp";
    put(&app, &owner, id, json!({"image_url": other}))
        .await
        .assert_ok()
        .assert_json_path("image_url", other);

    // Xem một món vẫn trả ảnh.
    app.get(format!("/menu/items/{id}"))
        .with_cookies_from(&owner)
        .header("Accept", "application/json")
        .await
        .assert_ok()
        .assert_json_path("image_url", other);

    // URL sai bị từ chối, không đổi dữ liệu.
    let long = format!("https://x.test/{}", "a".repeat(501));
    for bad in [
        json!("javascript:alert(1)"),
        json!("/uploads/item/a.webp"),
        json!(long),
        json!(123),
    ] {
        put(&app, &owner, id, json!({"image_url": bad}))
            .await
            .assert_status(422);
    }
    put(&app, &owner, id, json!({}))
        .await
        .assert_ok()
        .assert_json_path("image_url", other);

    // Xóa ảnh bằng null hoặc chuỗi rỗng.
    put(&app, &owner, id, json!({"image_url": null}))
        .await
        .assert_ok()
        .assert_json_path("image_url", Value::Null);
    put(&app, &owner, id, json!({"image_url": url}))
        .await
        .assert_ok()
        .assert_json_path("image_url", url);
    put(&app, &owner, id, json!({"image_url": "  "}))
        .await
        .assert_ok()
        .assert_json_path("image_url", Value::Null);

    // Nhân bản giữ ảnh.
    put(&app, &owner, id, json!({"image_url": url})).await.assert_ok();
    app.post(format!("/menu/items/{id}/duplicate"))
        .with_cookies_from(&owner)
        .header("Accept", "application/json")
        .await
        .assert_status(201)
        .assert_json_path("image_url", url);
    Ok(())
}

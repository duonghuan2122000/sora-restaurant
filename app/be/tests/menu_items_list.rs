//! C-05 và C-13 (món): danh sách lọc, xóa mềm, đổi trạng thái, sắp xếp lại trong danh mục.
use app::models::User;
use laravel::db;
use laravel::model::create;
use laravel::testing::TestResponse;
use laravel::testing::prelude::*;
use serde_json::json;

async fn login_owner(app: &Application) -> TestResponse {
    create!(User {
        name: "Chủ",
        email: "owner@sora.test",
        password: "secret-pass",
        role: "owner"
    })
    .await
    .unwrap();
    let response = app
        .post("/auth/login")
        .json(json!({"login": "owner@sora.test", "password": "secret-pass"}))
        .await;
    response.assert_ok();
    response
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

async fn item(app: &Application, owner: &TestResponse, cat: i64, name: &str, status: &str) -> i64 {
    let res = app
        .post("/menu/items")
        .with_cookies_from(owner)
        .header("Accept", "application/json")
        .json(json!({"category_id": cat, "name": name, "price": 45000, "station": "kitchen", "status": status}))
        .await;
    res.assert_status(201);
    res.json()["id"].as_i64().unwrap()
}

fn ids(res: &TestResponse) -> Vec<i64> {
    res.json()
        .as_array()
        .unwrap()
        .iter()
        .map(|v| v["id"].as_i64().unwrap())
        .collect()
}

#[laravel::test]
async fn loc_theo_danh_muc_trang_thai_va_ten(app: Application) -> laravel::Result<()> {
    let owner = login_owner(&app).await;
    let pho = category(&app, &owner, "Món nước").await;
    let com = category(&app, &owner, "Cơm").await;
    let bo = item(&app, &owner, pho, "Phở bò", "on_sale").await;
    let ga = item(&app, &owner, pho, "Phở gà", "sold_out").await;
    let com_ga = item(&app, &owner, com, "Cơm gà", "on_sale").await;

    let all = app
        .get("/menu/items")
        .with_cookies_from(&owner)
        .header("Accept", "application/json")
        .await;
    all.assert_ok();
    assert_eq!(ids(&all).len(), 3);

    let by_cat = app
        .get(format!("/menu/items?category_id={pho}"))
        .with_cookies_from(&owner)
        .header("Accept", "application/json")
        .await;
    assert_eq!(ids(&by_cat), vec![bo, ga]);

    let sold = app
        .get("/menu/items?status=sold_out")
        .with_cookies_from(&owner)
        .header("Accept", "application/json")
        .await;
    assert_eq!(ids(&sold), vec![ga]);

    // Tìm không phân biệt hoa thường; "gà" khớp cả Phở gà lẫn Cơm gà.
    let search = app
        .get("/menu/items?q=G%C3%A0")
        .with_cookies_from(&owner)
        .header("Accept", "application/json")
        .await;
    assert_eq!(ids(&search), vec![ga, com_ga]);

    let narrow = app
        .get("/menu/items?q=c%C6%A1m%20g")
        .with_cookies_from(&owner)
        .header("Accept", "application/json")
        .await;
    assert_eq!(ids(&narrow), vec![com_ga]);
    Ok(())
}

#[laravel::test]
async fn xoa_mem_mon_va_doi_trang_thai(app: Application) -> laravel::Result<()> {
    let owner = login_owner(&app).await;
    let cat = category(&app, &owner, "Tráng miệng").await;
    let id = item(&app, &owner, cat, "Chè", "on_sale").await;

    let status = app
        .patch(format!("/menu/items/{id}/status"))
        .with_cookies_from(&owner)
        .header("Accept", "application/json")
        .json(json!({"status": "sold_out"}))
        .await;
    status.assert_ok().assert_json_path("status", "sold_out");

    app.patch(format!("/menu/items/{id}/status"))
        .with_cookies_from(&owner)
        .header("Accept", "application/json")
        .json(json!({"status": "lạ"}))
        .await
        .assert_status(422);

    app.delete(format!("/menu/items/{id}"))
        .with_cookies_from(&owner)
        .header("Accept", "application/json")
        .await
        .assert_status(204);
    app.get(format!("/menu/items/{id}"))
        .with_cookies_from(&owner)
        .header("Accept", "application/json")
        .await
        .assert_status(404);

    // Dòng không bị xóa cứng: vẫn còn để giữ lịch sử đơn (BR-10).
    let kept = db::query!("SELECT COUNT(*) FROM menu_items WHERE id = {id} AND deleted_at IS NOT NULL")
        .scalar::<i64>()
        .await?
        .unwrap_or(0);
    assert_eq!(kept, 1);
    Ok(())
}

#[laravel::test]
async fn sap_xep_lai_mon_trong_danh_muc(app: Application) -> laravel::Result<()> {
    let owner = login_owner(&app).await;
    let cat = category(&app, &owner, "Khai vị").await;
    let a = item(&app, &owner, cat, "Gỏi", "on_sale").await;
    let b = item(&app, &owner, cat, "Chả giò", "on_sale").await;

    let res = app
        .post("/menu/items/reorder")
        .with_cookies_from(&owner)
        .header("Accept", "application/json")
        .json(json!({"category_id": cat, "ids": [b, a]}))
        .await;
    res.assert_ok();
    assert_eq!(ids(&res), vec![b, a]);

    app.post("/menu/items/reorder")
        .with_cookies_from(&owner)
        .header("Accept", "application/json")
        .json(json!({"category_id": cat, "ids": [a]}))
        .await
        .assert_status(422);
    Ok(())
}

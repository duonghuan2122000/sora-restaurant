//! C-03: bảng `menu_items`, xóa mềm, và xóa danh mục còn món → 409 `category_not_empty`.
use app::models::User;
use app::services::menu_items;
use laravel::db;
use laravel::model::create;
use laravel::testing::TestResponse;
use laravel::testing::prelude::*;
use serde_json::json;

async fn login_owner(app: &Application) -> laravel::Result<TestResponse> {
    create!(User {
        name: "Chủ",
        email: "owner@sora.test",
        password: "secret-pass",
        role: "owner"
    })
    .await?;
    let response = app
        .post("/auth/login")
        .json(json!({"login": "owner@sora.test", "password": "secret-pass"}))
        .await;
    response.assert_ok();
    Ok(response)
}

async fn new_category(name: &str) -> laravel::Result<i64> {
    let key = name.to_lowercase();
    db::query!("INSERT INTO categories (name, name_key, sort) VALUES ({name}, {key}, 1)")
        .insert()
        .await?;
    Ok(db::query!("SELECT MAX(id) FROM categories WHERE name_key = {key}")
        .scalar::<i64>()
        .await?
        .unwrap())
}

async fn new_item(category_id: i64, name: &str, price: i64) -> laravel::Result<i64> {
    let key = name.to_lowercase();
    db::query!(
        "INSERT INTO menu_items (category_id, name, name_key, price) VALUES ({category_id}, {name}, {key}, {price})"
    )
    .insert()
    .await?;
    Ok(
        db::query!("SELECT MAX(id) FROM menu_items WHERE category_id = {category_id}")
            .scalar::<i64>()
            .await?
            .unwrap(),
    )
}

async fn delete_category(app: &Application, owner: &TestResponse, id: i64) -> TestResponse {
    app.delete(format!("/menu/categories/{id}"))
        .with_cookies_from(owner)
        .header("Accept", "application/json")
        .await
}

#[laravel::test]
async fn luu_mon_voi_gia_nguyen_va_mac_dinh(_app: Application) -> laravel::Result<()> {
    let cat = new_category("Món chính").await?;
    let id = new_item(cat, "Phở bò", 55000).await?;
    let item = menu_items::find(id).await?.expect("món tồn tại");
    assert_eq!(item.price, 55000);
    assert_eq!(item.compare_price, None);
    assert_eq!(item.station, "kitchen");
    assert_eq!(item.status, "on_sale");
    assert_eq!(item.category_id, cat);
    Ok(())
}

#[laravel::test]
async fn gia_am_bi_tu_choi(_app: Application) -> laravel::Result<()> {
    let cat = new_category("Món chính").await?;
    let key = "x";
    let result =
        db::query!("INSERT INTO menu_items (category_id, name, name_key, price) VALUES ({cat}, 'X', {key}, -1)")
            .insert()
            .await;
    assert!(result.is_err());
    Ok(())
}

#[laravel::test]
async fn xoa_mem_an_khoi_truy_van_va_dung_lai_ten(_app: Application) -> laravel::Result<()> {
    let cat = new_category("Món chính").await?;
    let id = new_item(cat, "Phở bò", 55000).await?;
    assert!(menu_items::name_taken(cat, "PHỞ BÒ", None, None).await?);
    assert!(!menu_items::name_taken(cat, "PHỞ BÒ", Some(id), None).await?);

    assert!(menu_items::soft_delete(id).await?);
    assert!(menu_items::find(id).await?.is_none());
    assert!(!menu_items::name_taken(cat, "Phở bò", None, None).await?);
    assert!(!menu_items::soft_delete(id).await?);

    let giu_lai = db::query!("SELECT COUNT(*) FROM menu_items WHERE id = {id}")
        .scalar::<i64>()
        .await?;
    assert_eq!(giu_lai, Some(1));
    Ok(())
}

#[laravel::test]
async fn xoa_danh_muc_con_mon_bi_409(app: Application) -> laravel::Result<()> {
    let owner = login_owner(&app).await?;
    let cat = new_category("Đồ uống").await?;
    new_item(cat, "Trà đá", 5000).await?;
    assert_eq!(menu_items::count_in_category(cat).await?, 1);

    delete_category(&app, &owner, cat)
        .await
        .assert_status(409)
        .assert_json_path("code", "category_not_empty");

    let con = db::query!("SELECT COUNT(*) FROM categories WHERE id = {cat} AND deleted_at IS NULL")
        .scalar::<i64>()
        .await?;
    assert_eq!(con, Some(1));
    Ok(())
}

#[laravel::test]
async fn xoa_danh_muc_chi_con_mon_da_xoa_hoac_rong_thanh_cong(app: Application) -> laravel::Result<()> {
    let owner = login_owner(&app).await?;

    let cat = new_category("Tráng miệng").await?;
    let id = new_item(cat, "Chè", 15000).await?;
    menu_items::soft_delete(id).await?;
    assert_eq!(menu_items::count_in_category(cat).await?, 0);
    delete_category(&app, &owner, cat).await.assert_status(204);

    let empty = new_category("Rỗng").await?;
    delete_category(&app, &owner, empty).await.assert_status(204);
    Ok(())
}

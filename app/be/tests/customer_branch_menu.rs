//! D-09: `GET /api/customer/branches/{code}/menu` — menu chỉ xem theo mã chi nhánh, không tạo phiên bàn.
use laravel::db;
use laravel::testing::prelude::*;

async fn branch(code: &str, status: &str) -> i64 {
    db::query!("INSERT INTO branches (code, name, status) VALUES ({code}, {code}, {status})")
        .insert()
        .await
        .unwrap();
    db::query!("SELECT id FROM branches WHERE code = {code}")
        .scalar::<i64>()
        .await
        .unwrap()
        .unwrap()
}

async fn category() -> i64 {
    db::query!(
        "INSERT INTO categories (name, name_key, sort, visible, created_at, updated_at) \
         VALUES ('Nước', 'nước', 1, 1, NOW(), NOW())"
    )
    .insert()
    .await
    .unwrap();
    db::query!("SELECT MAX(id) FROM categories")
        .scalar::<i64>()
        .await
        .unwrap()
        .unwrap()
}

async fn item(cat: i64, name: &str, price: i64, status: &str) -> i64 {
    let key = name.to_lowercase();
    db::query!(
        "INSERT INTO menu_items (category_id, name, name_key, price, station, status, sort, created_at, updated_at) \
         VALUES ({cat}, {name}, {key}, {price}, 'bar', {status}, 1, NOW(), NOW())"
    )
    .insert()
    .await
    .unwrap();
    db::query!("SELECT MAX(id) FROM menu_items")
        .scalar::<i64>()
        .await
        .unwrap()
        .unwrap()
}

async fn override_price(branch_id: i64, item_id: i64, price: i64, sold_out: i64) {
    db::query!(
        "INSERT INTO branch_item_overrides (branch_id, item_id, enabled, sold_out, price, created_at, updated_at) \
         VALUES ({branch_id}, {item_id}, 1, {sold_out}, {price}, NOW(), NOW())"
    )
    .insert()
    .await
    .unwrap();
}

async fn session_count() -> i64 {
    db::query!("SELECT COUNT(*) FROM table_sessions")
        .scalar::<i64>()
        .await
        .unwrap()
        .unwrap_or(0)
}

#[laravel::test]
async fn menu_chi_xem_tra_dung_chi_nhanh_va_khong_tao_phien(app: Application) {
    let b = branch("d09-q1", "active").await;
    let cat = category().await;
    let tea = item(cat, "Trà đào", 30000, "on_sale").await;
    item(cat, "Món ẩn", 20000, "hidden").await;
    override_price(b, tea, 35000, 1).await;

    app.get("/api/customer/branches/d09-q1/menu")
        .await
        .assert_ok()
        .assert_json_path("branch.id", b)
        .assert_json_path("branch.code", "d09-q1")
        .assert_json_path("branch.name", "d09-q1")
        .assert_json_path("categories.0.name", "Nước")
        .assert_json_path("categories.0.items.0.name", "Trà đào")
        .assert_json_path("categories.0.items.0.price", 35000)
        .assert_json_path("categories.0.items.0.sold_out", true)
        .assert_json_path("categories.0.items.0.image_url", serde_json::Value::Null);

    assert_eq!(session_count().await, 0, "xem QR chung không được tạo phiên bàn");
}

#[laravel::test]
async fn ma_chi_nhanh_khong_ton_tai_tra_loi_rieng(app: Application) {
    app.get("/api/customer/branches/khong-ton-tai/menu")
        .await
        .assert_status(404)
        .assert_json_path("code", "invalid_branch_code");
}

#[laravel::test]
async fn chi_nhanh_tam_dong_hoac_da_dong_tra_branch_unavailable(app: Application) {
    branch("d09-paused", "paused").await;
    branch("d09-closed", "closed").await;

    for code in ["d09-paused", "d09-closed"] {
        app.get(format!("/api/customer/branches/{code}/menu"))
            .await
            .assert_status(409)
            .assert_json_path("code", "branch_unavailable");
    }
}

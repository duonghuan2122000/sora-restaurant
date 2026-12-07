//! P-01: migration `approval_status` trên `menu_items` và bảng `item_approvals`.
use app::models::User;
use laravel::db;
use laravel::model::create;
use laravel::testing::prelude::*;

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

async fn new_item(category_id: i64, name: &str) -> laravel::Result<i64> {
    let key = name.to_lowercase();
    db::query!("INSERT INTO menu_items (category_id, name, name_key, price) VALUES ({category_id}, {name}, {key}, 0)")
        .insert()
        .await?;
    Ok(db::query!("SELECT MAX(id) FROM menu_items WHERE name_key = {key}")
        .scalar::<i64>()
        .await?
        .unwrap())
}

#[laravel::test]
async fn mon_cu_co_approval_status_mac_dinh_la_approved(_app: Application) -> laravel::Result<()> {
    let cat = new_category("Món chính").await?;
    let id = new_item(cat, "Phở bò").await?;
    let status = db::query!("SELECT approval_status FROM menu_items WHERE id = {id}")
        .scalar::<String>()
        .await?
        .unwrap();
    assert_eq!(status, "approved");
    Ok(())
}

#[laravel::test]
async fn ghi_va_doc_duoc_mot_lan_gui_duyet(_app: Application) -> laravel::Result<()> {
    let manager = create!(User {
        name: "Quản lý",
        email: "manager-p01@sora.test",
        password: "secret-pass",
        role: "manager"
    })
    .await?;
    let cat = new_category("Đặc sản").await?;
    let item_id = new_item(cat, "Bún riêu đặc sản").await?;

    db::query!(
        "INSERT INTO item_approvals (item_id, proposed, submitted_by, submitted_at) \
         VALUES ({item_id}, '{{\"name\":\"Bún riêu đặc sản\"}}', {manager.id}, NOW())"
    )
    .insert()
    .await?;

    let row = db::query!(
        "SELECT item_id, submitted_by, decision, reject_reason FROM item_approvals WHERE item_id = {item_id}"
    )
    .select_one()
    .await?
    .expect("có bản ghi duyệt");
    assert_eq!(row.try_get::<i64>("item_id")?, item_id);
    assert_eq!(row.try_get::<i64>("submitted_by")?, manager.id);
    assert_eq!(row.try_get::<Option<String>>("decision")?, None);
    assert_eq!(row.try_get::<Option<String>>("reject_reason")?, None);
    Ok(())
}

//! E-10: truy vấn menu hiệu lực của chi nhánh.
use app::services::effective_menu::for_branch;
use laravel::db;
use laravel::testing::prelude::*;

async fn branch(code: &str) -> i64 {
    db::query!("INSERT INTO branches (code, name) VALUES ({code}, {code})")
        .insert()
        .await
        .unwrap();
    db::query!("SELECT id FROM branches WHERE code = {code}")
        .scalar::<i64>()
        .await
        .unwrap()
        .unwrap()
}

async fn category(visible: i64) -> i64 {
    db::query!("INSERT INTO categories (name, name_key, sort, visible, created_at, updated_at) VALUES ('N', 'n', 1, {visible}, NOW(), NOW())")
        .insert()
        .await
        .unwrap();
    db::query!("SELECT MAX(id) FROM categories")
        .scalar::<i64>()
        .await
        .unwrap()
        .unwrap()
}

async fn item(cat: i64, name: &str, price: i64, status: &str, owner_branch: Option<i64>) -> i64 {
    db::query!(
        "INSERT INTO menu_items (branch_id, category_id, name, name_key, price, station, status, sort, created_at, updated_at) \
         VALUES ({owner_branch}, {cat}, {name}, {name}, {price}, 'bar', {status}, 1, NOW(), NOW())"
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

async fn over(branch: i64, item: i64, enabled: i64, sold_out: i64, price: Option<i64>) {
    db::query!(
        "INSERT INTO branch_item_overrides (branch_id, item_id, enabled, sold_out, price, created_at, updated_at) \
         VALUES ({branch}, {item}, {enabled}, {sold_out}, {price}, NOW(), NOW())"
    )
    .insert()
    .await
    .unwrap();
}

#[laravel::test]
async fn menu_hieu_luc_ap_dung_ghi_de(_app: Application) -> laravel::Result<()> {
    let (a, b) = (branch("a").await, branch("b").await);
    let cat = category(1).await;
    let plain = item(cat, "plain", 30000, "on_sale", None).await;
    let priced = item(cat, "priced", 30000, "on_sale", None).await;
    let off = item(cat, "off", 30000, "on_sale", None).await;
    let hidden = item(cat, "hidden", 30000, "hidden", None).await;
    let sold_common = item(cat, "sold_common", 30000, "sold_out", None).await;
    let sold_branch = item(cat, "sold_branch", 30000, "on_sale", None).await;
    let own_a = item(cat, "own_a", 50000, "on_sale", Some(a)).await;
    over(a, priced, 1, 0, Some(25000)).await;
    over(a, off, 0, 0, None).await;
    over(a, sold_branch, 1, 1, None).await;
    over(b, off, 1, 0, None).await;

    let menu_a = for_branch(a).await?;
    let ids: Vec<i64> = menu_a.iter().map(|i| i.id).collect();
    assert_eq!(ids, vec![plain, priced, sold_common, sold_branch, own_a]);
    assert!(!ids.contains(&off) && !ids.contains(&hidden));
    let get = |id| menu_a.iter().find(|i| i.id == id).unwrap();
    assert_eq!(get(priced).price, 25000);
    assert_eq!(get(plain).price, 30000);
    assert!(get(sold_common).sold_out && get(sold_branch).sold_out && !get(plain).sold_out);

    let menu_b = for_branch(b).await?;
    assert!(menu_b.iter().any(|i| i.id == off) && !menu_b.iter().any(|i| i.id == own_a));
    assert_eq!(menu_b.iter().find(|i| i.id == priced).unwrap().price, 30000);
    Ok(())
}

/// C-08: menu hiệu lực trả `image_url` của món (null nếu không có ảnh).
#[laravel::test]
async fn tra_anh_mon_trong_menu_hieu_luc(_app: Application) -> laravel::Result<()> {
    let a = branch("a").await;
    let cat = category(1).await;
    let with_img = item(cat, "co_anh", 1000, "on_sale", None).await;
    let no_img = item(cat, "khong_anh", 1000, "on_sale", None).await;
    db::query!("UPDATE menu_items SET image_url = 'https://cdn.sora.test/uploads/item/a.webp' WHERE id = {with_img}")
        .update()
        .await
        .unwrap();
    let menu = for_branch(a).await?;
    let get = |id| menu.iter().find(|i| i.id == id).unwrap();
    assert_eq!(
        get(with_img).image_url.as_deref(),
        Some("https://cdn.sora.test/uploads/item/a.webp")
    );
    assert_eq!(get(no_img).image_url, None);
    Ok(())
}

/// E-09: khung giờ bán riêng của chi nhánh thay khung giờ món chung; không có thì dùng món chung.
#[laravel::test]
async fn khung_gio_ban_rieng_chi_nhanh(_app: Application) -> laravel::Result<()> {
    let (a, b) = (branch("a").await, branch("b").await);
    let cat = category(1).await;
    let common = item(cat, "common_window", 1000, "on_sale", None).await;
    let all_day = item(cat, "all_day", 1000, "on_sale", None).await;
    db::query!("UPDATE menu_items SET time_from = '06:00', time_to = '10:00' WHERE id = {common}")
        .update()
        .await?;
    db::query!(
        "INSERT INTO branch_item_overrides (branch_id, item_id, time_from, time_to, created_at, updated_at) \
         VALUES ({a}, {common}, '18:00', '02:00', NOW(), NOW())"
    )
    .insert()
    .await?;
    db::query!(
        "INSERT INTO branch_item_overrides (branch_id, item_id, time_from, time_to, created_at, updated_at) \
         VALUES ({a}, {all_day}, '07:00', '09:00', NOW(), NOW())"
    )
    .insert()
    .await?;

    let menu_a = for_branch(a).await?;
    let get = |menu: &[app::services::effective_menu::EffectiveItem], id| {
        menu.iter().find(|i| i.id == id).unwrap().window.clone()
    };
    assert_eq!(get(&menu_a, common), Some(("18:00".to_owned(), "02:00".to_owned())));
    assert_eq!(get(&menu_a, all_day), Some(("07:00".to_owned(), "09:00".to_owned())));
    let menu_b = for_branch(b).await?;
    assert_eq!(get(&menu_b, common), Some(("06:00".to_owned(), "10:00".to_owned())));
    assert_eq!(get(&menu_b, all_day), None);
    Ok(())
}

#[laravel::test]
async fn danh_muc_an_thi_bo_mon(_app: Application) -> laravel::Result<()> {
    let a = branch("a").await;
    let cat = category(0).await;
    item(cat, "x", 1000, "on_sale", None).await;
    assert!(for_branch(a).await?.is_empty());
    Ok(())
}

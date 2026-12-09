//! H-02: kiểm tra và định giá giỏ ở server.
use app::services::cart::{CartLine, LineError, price_cart};
use laravel::db;
use laravel::testing::prelude::*;

async fn last_id(table: &str) -> i64 {
    let r = match table {
        "branches" => db::query!("SELECT MAX(id) FROM branches").scalar::<i64>().await,
        "menu_items" => db::query!("SELECT MAX(id) FROM menu_items").scalar::<i64>().await,
        "option_groups" => db::query!("SELECT MAX(id) FROM option_groups").scalar::<i64>().await,
        "options" => db::query!("SELECT MAX(id) FROM options").scalar::<i64>().await,
        _ => db::query!("SELECT MAX(id) FROM categories").scalar::<i64>().await,
    };
    r.unwrap().unwrap()
}

async fn branch() -> i64 {
    db::query!("INSERT INTO branches (code, name) VALUES ('cp', 'cp')")
        .insert()
        .await
        .unwrap();
    last_id("branches").await
}

async fn item(cat: i64, name: &str, price: i64, status: &str, win: Option<(&str, &str)>) -> i64 {
    let (from, to) = (win.map(|w| w.0), win.map(|w| w.1));
    db::query!(
        "INSERT INTO menu_items (category_id, name, name_key, price, station, status, time_from, time_to, sort, created_at, updated_at) \
         VALUES ({cat}, {name}, {name}, {price}, 'bar', {status}, {from}, {to}, 1, NOW(), NOW())"
    )
    .insert()
    .await
    .unwrap();
    last_id("menu_items").await
}

async fn group(item: i64, min: i64, max: i64, opts: &[(&str, i64, i64)]) -> Vec<i64> {
    db::query!("INSERT INTO option_groups (name, min_select, max_select, created_at, updated_at) VALUES ('g', {min}, {max}, NOW(), NOW())")
        .insert()
        .await
        .unwrap();
    let g = last_id("option_groups").await;
    db::query!(
        "INSERT INTO item_option_groups (item_id, group_id, created_at, updated_at) VALUES ({item}, {g}, NOW(), NOW())"
    )
    .insert()
    .await
    .unwrap();
    let mut ids = Vec::new();
    for &(name, delta, sold) in opts {
        db::query!("INSERT INTO options (group_id, name, price_delta, sold_out, created_at, updated_at) VALUES ({g}, {name}, {delta}, {sold}, NOW(), NOW())")
            .insert()
            .await
            .unwrap();
        ids.push(last_id("options").await);
    }
    ids
}

fn line(item_id: i64, qty: i64, option_ids: Vec<i64>, seen_price: Option<i64>) -> CartLine {
    CartLine {
        item_id,
        qty,
        option_ids,
        seen_price,
    }
}

#[laravel::test]
async fn dinh_gia_va_loi_theo_dong(_app: Application) -> laravel::Result<()> {
    let b = branch().await;
    db::query!("INSERT INTO categories (name, name_key, sort, visible, created_at, updated_at) VALUES ('N', 'n', 1, 1, NOW(), NOW())")
        .insert()
        .await?;
    let cat = last_id("categories").await;
    let ok = item(cat, "ok", 30000, "on_sale", None).await;
    let sold = item(cat, "sold", 10000, "sold_out", None).await;
    let morning = item(cat, "morning", 10000, "on_sale", Some(("06:00", "10:00"))).await;
    let opt = group(ok, 1, 1, &[("lớn", 5000, 0), ("hết", 0, 1)]).await;
    // Món có nhóm bắt buộc chọn 1.
    let quote = price_cart(
        b,
        &[
            line(ok, 2, vec![opt[0]], Some(30000)),
            line(sold, 1, vec![], None),
            line(morning, 1, vec![], None),
            line(ok, 1, vec![opt[1]], None),
            line(ok, 1, vec![], None),
            line(ok, 1, vec![opt[0]], Some(25000)),
            line(ok, 0, vec![opt[0]], None),
            line(999_999, 1, vec![], None),
        ],
        12 * 60,
    )
    .await?;
    let l = &quote.lines;
    let p = l[0].as_ref().unwrap();
    assert_eq!((p.unit_price, p.line_total, quote.total), (35000, 70000, 70000));
    assert_eq!(l[1], Err(LineError::SoldOut));
    assert_eq!(
        l[2],
        Err(LineError::OutsideWindow {
            from: "06:00".into(),
            to: "10:00".into()
        })
    );
    assert_eq!(l[3], Err(LineError::InvalidOption)); // tùy chọn hết
    assert_eq!(l[4], Err(LineError::InvalidOption)); // thiếu nhóm bắt buộc
    assert_eq!(l[5], Err(LineError::PriceChanged { old: 25000, new: 30000 }));
    assert_eq!(l[6], Err(LineError::InvalidQty));
    assert_eq!(l[7], Err(LineError::Unavailable));
    assert!(!quote.is_ok());

    let in_time = price_cart(b, &[line(morning, 1, vec![], None)], 7 * 60).await?;
    assert!(in_time.is_ok());
    Ok(())
}

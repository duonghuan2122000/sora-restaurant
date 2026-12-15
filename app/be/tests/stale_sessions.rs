//! S-20: job đóng/cảnh báo phiên mở quá 6 giờ (BR-11).
use app::console::stale_sessions;
use laravel::db;
use laravel::testing::prelude::*;

async fn scalar(sql: laravel::Result<Option<i64>>) -> i64 {
    sql.unwrap().unwrap()
}

/// Dựng phiên mở đã 7 giờ (hoặc 1 giờ nếu `old` = false); `item` thêm 1 lượt có 1 món.
async fn session(code: &str, old: bool, item: bool) -> i64 {
    let hours = if old { 7 } else { 1 };
    db::query!("INSERT INTO branches (code, name) VALUES ({code}, {code})")
        .insert()
        .await
        .unwrap();
    let branch = scalar(
        db::query!("SELECT id FROM branches WHERE code = {code}")
            .scalar::<i64>()
            .await,
    )
    .await;
    db::query!("INSERT INTO areas (branch_id, name, name_key, created_at, updated_at) VALUES ({branch}, 'A', 'a', NOW(), NOW())").insert().await.unwrap();
    let area = scalar(
        db::query!("SELECT id FROM areas WHERE branch_id = {branch}")
            .scalar::<i64>()
            .await,
    )
    .await;
    let qr = format!("tok-{code}-aaaaaaaaaaaa");
    db::query!("INSERT INTO tables (branch_id, area_id, name, name_key, seats, qr_token, active, created_at, updated_at) VALUES ({branch}, {area}, 'B01', 'b01', 4, {qr}, 1, NOW(), NOW())").insert().await.unwrap();
    let table = scalar(
        db::query!("SELECT id FROM tables WHERE qr_token = {qr}")
            .scalar::<i64>()
            .await,
    )
    .await;
    let token = format!("sess-{code}-token-aaaaaaaaaaaa");
    db::query!("INSERT INTO table_sessions (branch_id, table_id, token, status, opened_at, created_at, updated_at) VALUES ({branch}, {table}, {token}, 'open', NOW() - INTERVAL {hours} HOUR, NOW(), NOW())").insert().await.unwrap();
    let id = scalar(
        db::query!("SELECT id FROM table_sessions WHERE token = {token}")
            .scalar::<i64>()
            .await,
    )
    .await;
    if item {
        db::query!(
            "INSERT INTO categories (name, name_key, created_at, updated_at) VALUES ({code}, {code}, NOW(), NOW())"
        )
        .insert()
        .await
        .unwrap();
        let cat = scalar(
            db::query!("SELECT id FROM categories WHERE name_key = {code}")
                .scalar::<i64>()
                .await,
        )
        .await;
        db::query!("INSERT INTO menu_items (category_id, name, name_key, price, created_at, updated_at) VALUES ({cat}, {code}, {code}, 1000, NOW(), NOW())").insert().await.unwrap();
        let mi = scalar(
            db::query!("SELECT id FROM menu_items WHERE name_key = {code}")
                .scalar::<i64>()
                .await,
        )
        .await;
        let key = format!("key-{code}");
        db::query!("INSERT INTO order_batches (session_id, idempotency_key, created_at, updated_at) VALUES ({id}, {key}, NOW() - INTERVAL {hours} HOUR, NOW())").insert().await.unwrap();
        let b = scalar(
            db::query!("SELECT id FROM order_batches WHERE idempotency_key = {key}")
                .scalar::<i64>()
                .await,
        )
        .await;
        db::query!("INSERT INTO order_items (batch_id, item_id, item_name_snapshot, unit_price_snapshot, qty, line_total, created_at, updated_at) VALUES ({b}, {mi}, 'x', 1000, 1, 1000, NOW(), NOW())").insert().await.unwrap();
    }
    id
}

async fn status(id: i64) -> String {
    db::query!("SELECT status FROM table_sessions WHERE id = {id}")
        .scalar::<String>()
        .await
        .unwrap()
        .unwrap()
}

async fn logs(id: i64, action: &str) -> i64 {
    scalar(
        db::query!("SELECT COUNT(*) FROM audit_logs WHERE entity_id = {id} AND action = {action}")
            .scalar::<i64>()
            .await,
    )
    .await
}

#[laravel::test]
async fn phien_rong_qua_6h_tu_dong_dong(_app: Application) -> laravel::Result<()> {
    let id = session("st-1", true, false).await;
    stale_sessions().await?;
    assert_eq!(status(id).await, "closed");
    assert_eq!(logs(id, "session.auto_close").await, 1);
    Ok(())
}

#[laravel::test]
async fn phien_co_mon_chi_canh_bao_mot_lan(_app: Application) -> laravel::Result<()> {
    let id = session("st-2", true, true).await;
    stale_sessions().await?;
    stale_sessions().await?;
    assert_eq!(status(id).await, "open");
    assert_eq!(logs(id, "session.stale_warning").await, 1);
    Ok(())
}

#[laravel::test]
async fn phien_moi_khong_bi_dong(_app: Application) -> laravel::Result<()> {
    let id = session("st-3", false, false).await;
    stale_sessions().await?;
    assert_eq!(status(id).await, "open");
    Ok(())
}

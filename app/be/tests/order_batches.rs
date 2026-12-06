//! H-01: bảng `order_batches`, `order_items` — cột, mặc định trạng thái, khóa gửi unique.
use laravel::db;
use laravel::testing::prelude::*;

async fn has_columns(table: &str, columns: impl laravel::db::schema::IntoColumns) -> bool {
    db::default_connection()
        .unwrap()
        .schema()
        .has_columns(table, columns)
        .await
        .unwrap()
}

async fn session() -> i64 {
    db::query!("INSERT INTO branches (code, name) VALUES ('ord-q1', 'Ord Q1')")
        .insert()
        .await
        .unwrap();
    let branch: i64 = db::query!("SELECT id FROM branches WHERE code = 'ord-q1'")
        .scalar::<i64>()
        .await
        .unwrap()
        .unwrap();
    db::query!("INSERT INTO areas (branch_id, name, name_key, sort, created_at, updated_at) VALUES ({branch}, 'Sảnh', 'sảnh', 1, NOW(), NOW())")
        .insert()
        .await
        .unwrap();
    let area: i64 = db::query!("SELECT id FROM areas WHERE branch_id = {branch}")
        .scalar::<i64>()
        .await
        .unwrap()
        .unwrap();
    db::query!(
        "INSERT INTO tables (branch_id, area_id, name, name_key, seats, qr_token, active, created_at, updated_at) \
         VALUES ({branch}, {area}, 'B01', 'b01', 4, 'tok-ord-b01-aaaaaaaaaaaa', 1, NOW(), NOW())"
    )
    .insert()
    .await
    .unwrap();
    let table: i64 = db::query!("SELECT id FROM tables WHERE branch_id = {branch}")
        .scalar::<i64>()
        .await
        .unwrap()
        .unwrap();
    db::query!(
        "INSERT INTO table_sessions (branch_id, table_id, token, created_at, updated_at) \
         VALUES ({branch}, {table}, 'ord-token-0001', NOW(), NOW())"
    )
    .insert()
    .await
    .unwrap();
    db::query!("SELECT id FROM table_sessions WHERE token = 'ord-token-0001'")
        .scalar::<i64>()
        .await
        .unwrap()
        .unwrap()
}

#[laravel::test]
async fn migrate_tao_du_cot_order_batches_va_order_items(_app: Application) {
    assert!(
        has_columns(
            "order_batches",
            [
                "id",
                "session_id",
                "idempotency_key",
                "source",
                "status",
                "note",
                "confirmed_by",
                "confirmed_at"
            ]
        )
        .await,
        "thiếu cột ở bảng order_batches"
    );
    assert!(
        has_columns(
            "order_items",
            [
                "id",
                "batch_id",
                "item_id",
                "item_name_snapshot",
                "unit_price_snapshot",
                "qty",
                "options_snapshot",
                "line_total",
                "status",
                "cancel_reason",
                "cancelled_by",
                "confirmed_at",
                "cooking_at",
                "ready_at",
                "served_at",
                "cancelled_at"
            ]
        )
        .await,
        "thiếu cột ở bảng order_items"
    );
}

#[laravel::test]
async fn lượt_gọi_mac_dinh_guest_pending_va_khóa_gửi_unique(_app: Application) {
    let session = session().await;
    db::query!(
        "INSERT INTO order_batches (session_id, idempotency_key, created_at, updated_at) \
         VALUES ({session}, 'idem-0001', NOW(), NOW())"
    )
    .insert()
    .await
    .unwrap();
    let row = db::query!("SELECT source, status FROM order_batches WHERE idempotency_key = 'idem-0001'")
        .select_one()
        .await
        .unwrap()
        .unwrap();
    assert_eq!(row.try_get::<String>("source").unwrap(), "guest");
    assert_eq!(row.try_get::<String>("status").unwrap(), "pending");

    let duplicate = db::query!(
        "INSERT INTO order_batches (session_id, idempotency_key, created_at, updated_at) \
         VALUES ({session}, 'idem-0001', NOW(), NOW())"
    )
    .insert()
    .await;
    assert!(duplicate.is_err(), "khóa gửi phải unique (BR-03)");
}

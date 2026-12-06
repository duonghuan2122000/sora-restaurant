//! F-01: bảng `table_sessions` — cột, mặc định trạng thái `open`, mã phiên unique.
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

async fn branch_and_table() -> (i64, i64) {
    db::query!("INSERT INTO branches (code, name) VALUES ('sess-q1', 'Sess Q1')")
        .insert()
        .await
        .unwrap();
    let branch: i64 = db::query!("SELECT id FROM branches WHERE code = 'sess-q1'")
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
         VALUES ({branch}, {area}, 'B01', 'b01', 4, 'tok-sess-b01-aaaaaaaaaaaa', 1, NOW(), NOW())"
    )
    .insert()
    .await
    .unwrap();
    let table: i64 = db::query!("SELECT id FROM tables WHERE branch_id = {branch}")
        .scalar::<i64>()
        .await
        .unwrap()
        .unwrap();
    (branch, table)
}

#[laravel::test]
async fn migrate_tao_du_cot_table_sessions(_app: Application) {
    assert!(
        has_columns(
            "table_sessions",
            [
                "id",
                "branch_id",
                "table_id",
                "token",
                "status",
                "opened_at",
                "closed_at",
                "items_total",
                "closed_by"
            ]
        )
        .await,
        "thiếu cột ở bảng table_sessions"
    );
}

#[laravel::test]
async fn phien_moi_mac_dinh_open_va_khong_trung_ma(_app: Application) {
    let (branch, table) = branch_and_table().await;
    db::query!(
        "INSERT INTO table_sessions (branch_id, table_id, token, created_at, updated_at) \
         VALUES ({branch}, {table}, 'sess-token-unique-0001', NOW(), NOW())"
    )
    .insert()
    .await
    .unwrap();
    let row = db::query!("SELECT status, items_total FROM table_sessions WHERE token = 'sess-token-unique-0001'")
        .select_one()
        .await
        .unwrap()
        .unwrap();
    assert_eq!(row.try_get::<String>("status").unwrap(), "open");
    assert_eq!(row.try_get::<i64>("items_total").unwrap(), 0);

    let duplicate = db::query!(
        "INSERT INTO table_sessions (branch_id, table_id, token, created_at, updated_at) \
         VALUES ({branch}, {table}, 'sess-token-unique-0001', NOW(), NOW())"
    )
    .insert()
    .await;
    assert!(duplicate.is_err(), "mã phiên phải unique");
}

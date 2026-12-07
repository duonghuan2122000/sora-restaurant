use app::seeders;
use laravel::db;
use laravel::hash;
use laravel::testing::prelude::*;

async fn count(table: &str) -> i64 {
    db::table(table).count().await.unwrap() as i64
}

#[laravel::test]
async fn seed_tao_du_du_lieu_mau(app: Application) {
    app.seed(seeders::database).await;

    assert_eq!(count("brand_settings").await, 1);
    assert_eq!(count("branches").await, 2);
    assert_eq!(count("users").await, 4);
    // manager 2 chi nhánh, staff 1, kitchen 1, owner không có
    assert_eq!(count("user_branches").await, 4);

    for role in ["owner", "manager", "staff", "kitchen"] {
        let row = db::query!("SELECT COUNT(*) AS n FROM users WHERE role = {role} AND active = true")
            .select_one()
            .await
            .unwrap()
            .unwrap();
        assert_eq!(row.try_get::<i64>("n").unwrap(), 1, "vai trò {role}");
    }

    let row = db::query!("SELECT COUNT(*) AS n FROM branches WHERE auto_confirm = false")
        .select_one()
        .await
        .unwrap()
        .unwrap();
    assert_eq!(row.try_get::<i64>("n").unwrap(), 2);

    let owner_links = db::query!(
        "SELECT COUNT(*) AS n FROM user_branches ub JOIN users u ON u.id = ub.user_id WHERE u.role = 'owner'"
    )
    .select_one()
    .await
    .unwrap()
    .unwrap();
    assert_eq!(owner_links.try_get::<i64>("n").unwrap(), 0);
}

#[laravel::test]
async fn mat_khau_mau_duoc_bam(_app: Application) {
    seeders::database().await.unwrap();

    let rows = db::query!("SELECT password FROM users").select().await.unwrap();
    assert_eq!(rows.len(), 4);
    for row in rows {
        let stored = row.try_get::<String>("password").unwrap();
        assert_ne!(stored, seeders::SAMPLE_PASSWORD);
        assert!(hash::check(seeders::SAMPLE_PASSWORD, &stored).await);
    }
}

#[laravel::test]
async fn chay_lai_seed_khong_tao_trung(_app: Application) {
    seeders::database().await.unwrap();

    let (batches_lan_1, items_lan_1) = (count("order_batches").await, count("order_items").await);
    assert!(batches_lan_1 > 0 && items_lan_1 > 0, "lần seed đầu phải tạo đơn mẫu");

    seeders::database().await.unwrap();

    assert_eq!(count("brand_settings").await, 1);
    assert_eq!(count("branches").await, 2);
    assert_eq!(count("users").await, 4);
    assert_eq!(count("user_branches").await, 4);
    assert_eq!(
        count("order_batches").await,
        batches_lan_1,
        "chạy lại seed không được tạo trùng order_batches"
    );
    assert_eq!(
        count("order_items").await,
        items_lan_1,
        "chạy lại seed không được tạo trùng order_items"
    );
}

#[laravel::test]
async fn seed_don_mau_nhieu_ngay_nhieu_chi_nhanh(app: Application) {
    app.seed(seeders::database).await;

    let branches_with_orders = db::query!(
        "SELECT COUNT(DISTINCT branch_id) AS n FROM table_sessions ts \
         JOIN order_batches ob ON ob.session_id = ts.id WHERE ob.idempotency_key LIKE 'seed-r00-%'"
    )
    .select_one()
    .await
    .unwrap()
    .unwrap();
    assert_eq!(
        branches_with_orders.try_get::<i64>("n").unwrap(),
        2,
        "dữ liệu mẫu phải trải trên 2 chi nhánh"
    );

    let distinct_days = db::query!(
        "SELECT COUNT(DISTINCT DATE(opened_at)) AS n FROM table_sessions ts \
         JOIN order_batches ob ON ob.session_id = ts.id WHERE ob.idempotency_key LIKE 'seed-r00-%'"
    )
    .select_one()
    .await
    .unwrap()
    .unwrap();
    assert!(
        distinct_days.try_get::<i64>("n").unwrap() >= 7,
        "dữ liệu mẫu phải trải trên nhiều ngày"
    );

    let cancelled = db::query!(
        "SELECT COUNT(*) AS n FROM order_items oi JOIN order_batches ob ON ob.id = oi.batch_id \
         WHERE ob.idempotency_key LIKE 'seed-r00-%' AND oi.status = 'cancelled'"
    )
    .select_one()
    .await
    .unwrap()
    .unwrap();
    assert!(
        cancelled.try_get::<i64>("n").unwrap() > 0,
        "phải có món bị hủy để báo cáo hủy món dùng được"
    );

    // "Doanh thu" = giá trị món đã phục vụ của các bàn đã đóng (không tính món hủy).
    let revenue = db::query!(
        "SELECT COALESCE(SUM(oi.line_total), 0) AS n FROM order_items oi \
         JOIN order_batches ob ON ob.id = oi.batch_id JOIN table_sessions ts ON ts.id = ob.session_id \
         WHERE ob.idempotency_key LIKE 'seed-r00-%' AND oi.status = 'served' AND ts.status = 'closed'"
    )
    .select_one()
    .await
    .unwrap()
    .unwrap();
    assert!(
        revenue.try_get::<i64>("n").unwrap() > 0,
        "doanh thu từ món đã phục vụ phải dương"
    );

    let session_khong_doanh_thu =
        db::query!("SELECT COUNT(*) AS n FROM table_sessions WHERE items_total = 0 AND status = 'closed'")
            .select_one()
            .await
            .unwrap()
            .unwrap();
    assert!(
        session_khong_doanh_thu.try_get::<i64>("n").unwrap() > 0,
        "phải có phiên bàn không doanh thu (toàn bộ món bị hủy)"
    );
}

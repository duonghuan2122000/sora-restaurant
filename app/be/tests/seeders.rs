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
    seeders::database().await.unwrap();

    assert_eq!(count("brand_settings").await, 1);
    assert_eq!(count("branches").await, 2);
    assert_eq!(count("users").await, 4);
    assert_eq!(count("user_branches").await, 4);
}

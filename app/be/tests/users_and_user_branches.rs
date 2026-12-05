use laravel::db;
use laravel::testing::prelude::*;

async fn columns(table: &str) -> Vec<String> {
    db::query!(
        "SELECT column_name FROM information_schema.columns WHERE table_schema = DATABASE() AND table_name = {table}"
    )
    .select()
    .await
    .unwrap()
    .iter()
    .map(|r| r.try_get::<String>("column_name").unwrap())
    .collect()
}

async fn insert_user(name: &str, email: Option<&str>, phone: Option<&str>) -> laravel::Result<()> {
    db::query!("INSERT INTO users (name, email, phone, password) VALUES ({name}, {email}, {phone}, 'x')")
        .insert()
        .await
        .map(|_| ())
}

#[laravel::test]
async fn migrate_tao_du_cot_users_va_user_branches(_app: Application) {
    let users = columns("users").await;
    for c in ["id", "name", "email", "phone", "password", "role", "active"] {
        assert!(users.iter().any(|n| n == c), "thiếu cột users.{c}");
    }
    let ub = columns("user_branches").await;
    for c in ["id", "user_id", "branch_id", "station"] {
        assert!(ub.iter().any(|n| n == c), "thiếu cột user_branches.{c}");
    }
}

#[laravel::test]
async fn nguoi_dung_moi_co_mac_dinh_staff_va_active(_app: Application) {
    insert_user("A", Some("a@sora.test"), None).await.unwrap();
    let row = db::query!("SELECT role, active FROM users WHERE email = 'a@sora.test'")
        .select_one()
        .await
        .unwrap()
        .unwrap();
    assert_eq!(row.try_get::<String>("role").unwrap(), "staff");
    assert!(row.try_get::<bool>("active").unwrap());
}

#[laravel::test]
async fn phone_va_email_duy_nhat_nhung_cho_phep_trong(_app: Application) {
    insert_user("A", Some("a@sora.test"), Some("0900000001")).await.unwrap();
    assert!(insert_user("B", Some("b@sora.test"), Some("0900000001")).await.is_err());
    assert!(insert_user("C", Some("a@sora.test"), Some("0900000002")).await.is_err());
    // nhiều giá trị trống không tính là trùng
    insert_user("D", None, None).await.unwrap();
    insert_user("E", None, None).await.unwrap();
}

#[laravel::test]
async fn role_ngoai_enum_bi_tu_choi(_app: Application) {
    let r = db::query!("INSERT INTO users (name, email, password, role) VALUES ('X', 'x@sora.test', 'x', 'admin')")
        .insert()
        .await;
    assert!(r.is_err());
}

#[laravel::test]
async fn phan_cong_chi_nhanh(_app: Application) {
    insert_user("A", Some("a@sora.test"), None).await.unwrap();
    db::query!("INSERT INTO branches (code, name) VALUES ('q1', 'Q1'), ('q2', 'Q2')")
        .insert()
        .await
        .unwrap();
    let uid: i64 = db::query!("SELECT id FROM users WHERE email = 'a@sora.test'")
        .select_one()
        .await
        .unwrap()
        .unwrap()
        .try_get("id")
        .unwrap();

    db::query!("INSERT INTO user_branches (user_id, branch_id, station) SELECT {uid}, id, NULL FROM branches")
        .insert()
        .await
        .unwrap();

    let dup =
        db::query!("INSERT INTO user_branches (user_id, branch_id) SELECT {uid}, id FROM branches WHERE code = 'q1'")
            .insert()
            .await;
    assert!(dup.is_err(), "giao trùng chi nhánh phải bị từ chối");

    db::query!("DELETE FROM branches WHERE code = 'q1'")
        .delete()
        .await
        .unwrap();
    let n: i64 = db::query!("SELECT COUNT(*) AS n FROM user_branches")
        .select_one()
        .await
        .unwrap()
        .unwrap()
        .try_get("n")
        .unwrap();
    assert_eq!(n, 1, "xóa chi nhánh phải xóa phân công đi kèm");
}

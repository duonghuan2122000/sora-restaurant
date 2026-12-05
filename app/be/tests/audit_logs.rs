use app::audit::{self, AuditEntry};
use laravel::db;
use laravel::testing::prelude::*;
use serde_json::json;

async fn seed_user_and_branch() -> (i64, i64) {
    db::query!("INSERT INTO users (name, email, password, role) VALUES ('Quản lý', 'q@sora.test', 'x', 'manager')")
        .insert()
        .await
        .unwrap();
    db::query!("INSERT INTO branches (code, name) VALUES ('q1', 'Chi nhánh 1')")
        .insert()
        .await
        .unwrap();
    let user = db::query!("SELECT id FROM users WHERE email = 'q@sora.test'")
        .select_one()
        .await
        .unwrap()
        .unwrap();
    let branch = db::query!("SELECT id FROM branches WHERE code = 'q1'")
        .select_one()
        .await
        .unwrap()
        .unwrap();
    (user.try_get::<i64>("id").unwrap(), branch.try_get::<i64>("id").unwrap())
}

async fn count_logs() -> i64 {
    db::query!("SELECT COUNT(*) AS n FROM audit_logs")
        .select_one()
        .await
        .unwrap()
        .unwrap()
        .try_get::<i64>("n")
        .unwrap()
}

#[laravel::test]
async fn migrate_tao_bang_audit_logs(_app: Application) {
    let ok = db::default_connection()
        .unwrap()
        .schema()
        .has_columns(
            "audit_logs",
            [
                "id",
                "branch_id",
                "user_id",
                "action",
                "entity",
                "entity_id",
                "before",
                "after",
                "at",
            ],
        )
        .await
        .unwrap();
    assert!(ok, "thiếu cột ở bảng audit_logs");
}

#[laravel::test]
async fn ghi_va_doc_lai_day_du_before_after(_app: Application) {
    let (user_id, branch_id) = seed_user_and_branch().await;
    let before = json!({"name": "Phở bò", "price": 50000});
    let after = json!({"name": "Phở bò tái", "price": 55000});
    audit::record(
        AuditEntry::new("price.update", "menu_item")
            .user(user_id)
            .branch(branch_id)
            .entity_id(7)
            .before(before.clone())
            .after(after.clone()),
    )
    .await
    .unwrap();

    let row = db::query!("SELECT * FROM audit_logs")
        .select_one()
        .await
        .unwrap()
        .unwrap();
    assert_eq!(row.try_get::<i64>("user_id").unwrap(), user_id);
    assert_eq!(row.try_get::<i64>("branch_id").unwrap(), branch_id);
    assert_eq!(row.try_get::<String>("action").unwrap(), "price.update");
    assert_eq!(row.try_get::<String>("entity").unwrap(), "menu_item");
    assert_eq!(row.try_get::<String>("entity_id").unwrap(), "7");
    assert_eq!(row.try_get::<serde_json::Value>("before").unwrap(), before);
    assert_eq!(row.try_get::<serde_json::Value>("after").unwrap(), after);
    let n = db::query!("SELECT COUNT(*) AS n FROM audit_logs WHERE at IS NOT NULL")
        .select_one()
        .await
        .unwrap()
        .unwrap();
    assert_eq!(n.try_get::<i64>("n").unwrap(), 1);
}

#[laravel::test]
async fn cho_phep_thieu_before_after_chi_nhanh_va_nguoi_dung(_app: Application) {
    audit::record(AuditEntry::new("menu_item.create", "menu_item").after(json!({"name": "Trà đá"})))
        .await
        .unwrap();
    audit::record(AuditEntry::new("menu_item.delete", "menu_item").before(json!({"name": "Trà đá"})))
        .await
        .unwrap();
    let row = db::query!("SELECT branch_id, user_id, entity_id FROM audit_logs ORDER BY id LIMIT 1")
        .select_one()
        .await
        .unwrap()
        .unwrap();
    assert!(row.try_get::<Option<i64>>("branch_id").unwrap().is_none());
    assert!(row.try_get::<Option<i64>>("user_id").unwrap().is_none());
    assert_eq!(count_logs().await, 2);
}

#[laravel::test]
async fn xoa_nguoi_dung_va_chi_nhanh_van_giu_nhat_ky(_app: Application) {
    let (user_id, branch_id) = seed_user_and_branch().await;
    audit::record(
        AuditEntry::new("table.close", "table_session")
            .user(user_id)
            .branch(branch_id),
    )
    .await
    .unwrap();
    db::query!("DELETE FROM users WHERE id = {user_id}")
        .delete()
        .await
        .unwrap();
    db::query!("DELETE FROM branches WHERE id = {branch_id}")
        .delete()
        .await
        .unwrap();
    assert_eq!(count_logs().await, 1);
    let row = db::query!("SELECT branch_id, user_id FROM audit_logs")
        .select_one()
        .await
        .unwrap()
        .unwrap();
    assert!(row.try_get::<Option<i64>>("user_id").unwrap().is_none());
    assert!(row.try_get::<Option<i64>>("branch_id").unwrap().is_none());
}

#[laravel::test]
async fn action_hoac_entity_rong_bi_tu_choi(_app: Application) {
    assert!(audit::record(AuditEntry::new("", "menu_item")).await.is_err());
    assert!(audit::record(AuditEntry::new("price.update", "  ")).await.is_err());
    assert_eq!(count_logs().await, 0);
}
